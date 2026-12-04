use laravel::{Result, prelude::*, session::Session};

use crate::models::Incident;

pub(crate) async fn show(Params(key): Params<String>, session: Session) -> Result<Redirect> {
    let incident = Incident::query()
        .filter(Incident::access_key.eq(key))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    session.put("joined-incident", &incident.id);

    Ok(Redirect::to(format!("/incidents/{}", incident.id)).status(303))
}
