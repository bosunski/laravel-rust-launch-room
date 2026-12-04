use laravel::model::model;

#[model(table = "lab_receipts", connection = "lab")]
pub(crate) struct Receipt {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) status: String,
    pub(crate) detail: String,
}
