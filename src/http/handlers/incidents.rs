use laravel::{
    Result,
    auth::Auth,
    inertia::{self, Page, props},
    model::{create, row},
    prelude::*,
    session::Session,
    validation::{ValidRequest, invalid},
};

use crate::{
    actions::incidents::{WORKSPACE, visible, workspace},
    jobs::incident_followup::StartIncidentFollowup,
    models::{Incident, IncidentEvidence, IncidentUser, Service, TimelineEntry},
    worker::{
        bindings::{DISK, LIVE},
        incident_timeline::IncidentTimeline,
    },
};

const SERVICES: [(&str, &str); 3] = [("api", "API"), ("checkout", "Checkout"), ("dashboard", "Dashboard")];

#[laravel::query]
pub(crate) struct Filters {
    state: Option<String>,
}

#[laravel::input(fills = Incident)]
#[validate(anyone)]
pub(crate) struct Report {
    #[validate(required, max_length(120))]
    title: String,
    #[validate(required, max_length(16))]
    service_id: String,
    #[validate(required, max_length(2))]
    severity: String,
}

pub(crate) async fn index(session: Session, auth: Auth<IncidentUser>, Query(filters): Query<Filters>) -> Result<Page> {
    let workspace_id = workspace(&session);
    let status = filters.state.as_deref().unwrap_or("active");
    let mut query = Incident::query().filter(Incident::workspace_id.eq(workspace_id.as_str()));
    query = match status {
        "all" => query,
        "resolved" => query.filter(Incident::state.eq("resolved")),
        _ => query.filter(Incident::state.ne("resolved")),
    };

    let incidents = query
        .with(Incident::service)
        .order_by(Incident::opened_at.desc())
        .order_by(Incident::id.desc())
        .paginate(10)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "Incidents/Index",
        props! { incidents => incidents, filter => status, account => auth.user().await?.map(|user| user.name.clone()), statusUrl => format!("/status/{workspace_id}") },
    ))
}

pub(crate) async fn create() -> Page {
    inertia::render("Incidents/Create", props! { services => SERVICES })
}

pub(crate) async fn store(session: Session, input: ValidRequest<Report>) -> Result<Redirect> {
    let (input, request) = input.into_parts();
    let Some((service, name)) = SERVICES.iter().find(|(service, _)| *service == input.service_id) else {
        invalid! { service_id => "Choose a service." };
    };
    if !matches!(input.severity.as_str(), "P1" | "P2" | "P3") {
        invalid! { severity => "Choose a severity." };
    }

    let workspace_id = workspace(&session);
    Service::upsert(
        [row!(Service {
            id: *service,
            name: *name
        })],
        [Service::id],
        [Service::name],
    )
    .await?;
    let id = laravel::str::uuid().to_string();
    let access_key = laravel::str::uuid().to_string();
    let env = request
        .extension::<worker::Env>()
        .ok_or_else(|| laravel::Error::msg("Missing Worker environment"))?;
    IncidentTimeline::stub(env, &id)
        .map_err(crate::worker::binding_error)?
        .record_opened()
        .await?;
    let now = laravel::now().timestamp().as_millisecond();
    let incident = create!(Incident {
        id,
        workspace_id,
        access_key,
        opened_at: now,
        reminder_at: now + 60_000,
        state: "investigating",
        attention: "queued",
        reminded_at: None::<i64>,
        ..input
    })
    .await?;

    if let Err(error) = (StartIncidentFollowup {
        id: incident.id.clone(),
    })
    .dispatch()
    .await
    {
        worker::console_error!("Incident follow-up dispatch failed: {error}");
    }

    Ok(Redirect::to(format!("/incidents/{}", incident.id)).status(303))
}

pub(crate) async fn show(Params(id): Params<String>, session: Session) -> Result<Page> {
    let incident = visible(&id, &session).await?;
    let timeline = TimelineEntry::query()
        .order_by(TimelineEntry::recorded_at.desc())
        .order_by(TimelineEntry::id.desc())
        .limit(50)
        .get()
        .await?;
    let evidence = IncidentEvidence::query()
        .order_by(IncidentEvidence::uploaded_at.desc())
        .order_by(IncidentEvidence::id.desc())
        .limit(50)
        .get()
        .await?;
    let owner = session.get::<String>(WORKSPACE).as_deref() == Some(&incident.workspace_id);
    let report = laravel::storage::disk(DISK)?
        .exists(&format!("incidents/{id}/report.json"))
        .await?;

    let share_url = owner.then(|| format!("/join/{}", incident.access_key));
    Ok(inertia::render(
        "Incidents/Show",
        props! {
            shareUrl => share_url,
            statusUrl => format!("/status/{}", incident.workspace_id),
            incident => incident,
            timeline => timeline,
            evidence => evidence,
            report => report,
        },
    ))
}

pub(crate) async fn subscribe(Params(id): Params<String>, session: Session, request: Request) -> Result<Response> {
    let incident = visible(&id, &session).await?;
    laravel_workers::broadcast::subscribe(request, LIVE, &incident.access_key).await
}
