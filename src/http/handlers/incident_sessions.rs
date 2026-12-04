use laravel::{
    Result,
    auth::Auth,
    hash::Password,
    inertia::{self, Page, props},
    model::create,
    prelude::*,
    session::Session,
    validation::{ValidRequest, invalid},
};

use crate::{
    actions::incidents::{WORKSPACE, workspace},
    models::IncidentUser,
};

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Register {
    #[validate(required, max_length(80))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required, min_length(12))]
    password: Password,
}

pub(crate) async fn new() -> Page {
    inertia::render("Incidents/Account", props! { registering => false })
}

pub(crate) async fn registration() -> Page {
    inertia::render("Incidents/Account", props! { registering => true })
}

pub(crate) async fn register(
    auth: Auth<IncidentUser>,
    session: Session,
    input: ValidRequest<Register>,
) -> Result<Redirect> {
    if auth.check().await? {
        return Ok(Redirect::to("/").status(303));
    }

    let (input, _) = input.into_parts();
    if IncidentUser::query()
        .filter(IncidentUser::email.eq(input.email.as_str()))
        .exists()
        .await?
    {
        invalid! { email => "An account already uses this email." };
    }

    let workspace_id = workspace(&session);
    let user = create!(IncidentUser {
        id: laravel::str::uuid(),
        workspace_id: &workspace_id,
        name: input.name,
        email: input.email,
        password: input.password,
    })
    .await?;
    auth.login(&user).await?;
    session.put(WORKSPACE, workspace_id);

    Ok(Redirect::to("/").status(303))
}

pub(crate) async fn store(auth: Auth<IncidentUser>, session: Session, input: ValidRequest<Login>) -> Result<Redirect> {
    let (input, _) = input.into_parts();
    let user = auth.attempt(&input.email, &input.password).await?;
    session.put(WORKSPACE, &user.workspace_id);

    Ok(Redirect::to("/").status(303))
}

pub(crate) async fn destroy(auth: Auth<IncidentUser>, session: Session) -> Result<Redirect> {
    auth.logout().await?;
    session.invalidate()?;

    Ok(Redirect::to("/").status(303))
}
