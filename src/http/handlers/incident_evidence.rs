use base64::{Engine, engine::general_purpose::STANDARD};
use laravel::{
    Result,
    model::create,
    prelude::*,
    session::Session,
    storage::FileResponse,
    validation::{ValidRequest, invalid},
};

use crate::{
    actions::incidents::{notify, visible},
    models::IncidentEvidence,
    worker::bindings::DISK,
};

#[laravel::input]
#[validate(anyone)]
pub(crate) struct Upload {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(87384))]
    content: String,
}

pub(crate) async fn store(
    Params(id): Params<String>,
    session: Session,
    input: ValidRequest<Upload>,
) -> Result<Redirect> {
    let incident = visible(&id, &session).await?;
    let (input, _) = input.into_parts();
    let Ok(bytes) = STANDARD.decode(input.content) else {
        invalid! { content => "Choose a PNG, JPEG or PDF file." };
    };
    if bytes.len() > 64 * 1024 {
        invalid! { content => "Choose a file up to 64 KB." };
    }
    let Some(kind) = infer::get(&bytes).filter(|kind| matches!(kind.extension(), "png" | "jpg" | "pdf")) else {
        invalid! { content => "Choose a PNG, JPEG or PDF file." };
    };

    let filename = input.name.rsplit(['/', '\\']).next().unwrap_or_default();
    let stem = filename.rsplit_once('.').map_or(filename, |(stem, _)| stem);
    let stem = stem
        .chars()
        .filter(|character| !character.is_control())
        .take(100)
        .collect::<String>();
    let stem = if stem.trim().is_empty() {
        "evidence"
    } else {
        stem.trim()
    };
    let name = format!("{stem}.{}", kind.extension());
    let file_id = laravel::str::uuid().to_string();
    let path = format!("incidents/{id}/evidence/{file_id}.{}", kind.extension());
    laravel::storage::disk(DISK)?.put(&path, bytes).await?;
    if let Err(error) = create!(IncidentEvidence {
        id: file_id,
        name,
        path: &path,
        uploaded_at: laravel::now().timestamp().as_millisecond(),
    })
    .await
    {
        if let Err(cleanup) = laravel::storage::disk(DISK)?.delete(&path).await {
            worker::console_error!("Could not clean up unattached incident evidence: {cleanup}");
        }
        return Err(error);
    }

    notify(&incident.access_key).await;
    Ok(Redirect::to(format!("/incidents/{id}")).status(303))
}

pub(crate) async fn show(Params((id, evidence)): Params<(String, String)>, session: Session) -> Result<FileResponse> {
    visible(&id, &session).await?;
    let evidence = IncidentEvidence::query()
        .filter(IncidentEvidence::id.eq(evidence))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    Ok(laravel::storage::disk(DISK)?
        .download(&evidence.path)?
        .name(evidence.name))
}
