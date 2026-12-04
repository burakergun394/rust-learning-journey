pub fn run() {

    println!("--- Exercise Start ---");

    let success_response = ApiResponse::Success(String::from("User created successfully"));
    success_response.print_response();
    let not_found_response = ApiResponse::NotFound;
    not_found_response.print_response();
    let unauthorized_response = ApiResponse::Unauthorized;
    unauthorized_response.print_response();
    let bad_request_response = ApiResponse::BadRequest(String::from("Invalid email address"));
    bad_request_response.print_response();
    let internal_server_error_response = ApiResponse::InternalServerError(String::from("Database connection failed"));
    internal_server_error_response.print_response();

    println!("--- Exercise End ---");
}

enum ApiResponse {
    Success(String),
    NotFound,
    Unauthorized,
    BadRequest(String),
    InternalServerError(String),
}

impl ApiResponse {
    fn status_code(&self) -> u16 {
        match self {
            Self::Success(_) => 200,
            Self::NotFound => 404,
            Self::Unauthorized => 401,
            Self::BadRequest(_) => 400,
            Self::InternalServerError(_) => 500,
        }
    }

    fn print_response(&self) {
        let status_code = self.status_code();

        let message = match self {
            Self::Success(message)
            | Self::BadRequest(message)
            | Self::InternalServerError(message) => message.as_str(),
            Self::NotFound => "Not Found",
            Self::Unauthorized => "Unauthorized",
        };

        println!("{status_code} - {message}");
    }
}