use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

#[derive(Debug)]
pub enum AppError {
    NotFound,
    BadRequest(&'static str),
    Database(sqlx::Error),
    Template(askama::Error),    
}


impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not found").into_response(),

            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg).into_response(),

            AppError::Database(err) => {
                // Full details go to the terminal; the browser gets a generic
                // message so we never leak internals.
                eprintln!("database error: {err}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong.").into_response()
            }

            AppError::Template(err) => {
                eprintln!("template error: {err}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong.").into_response()
            }
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err) 
        
    }
    
}


impl From<askama::Error> for AppError {
    fn from(err: askama::Error) -> Self {
        AppError::Template(err) 
        
    }
    
}
