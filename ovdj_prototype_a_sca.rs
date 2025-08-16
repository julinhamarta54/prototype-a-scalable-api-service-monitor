use actix_web::{web, App, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use tracing::{error, info};

// API endpoint for monitoring service health
#[derive(Deserialize)]
struct HealthCheckRequest {
    service_id: String,
}

#[derive(Serialize)]
struct HealthCheckResponse {
    status: String,
    message: String,
}

// API endpoint for listing all monitored services
#[derive(Serialize)]
struct ListServicesResponse {
    services: Vec<String>,
}

// In-memory storage for monitored services
struct ServiceMonitor {
    services: Vec<String>,
}

impl ServiceMonitor {
    fn new() -> Self {
        ServiceMonitor { services: vec![] }
    }

    fn add_service(&mut self, service_id: String) {
        self.services.push(service_id);
    }

    fn get_services(&self) -> Vec<String> {
        self.services.clone()
    }
}

// API specification
async fn health_check(req: web::Json<HealthCheckRequest>) -> impl Responder {
    let service_id = req.service_id.clone();
    let mut service_monitor = ServiceMonitor::new();
    service_monitor.add_service(service_id);
    info!("Service {} added to monitor", service_id);
    let response = HealthCheckResponse {
        status: "OK".to_string(),
        message: format!("Service {} is healthy", service_id),
    };
    web::Json(response)
}

async fn list_services() -> impl Responder {
    let service_monitor = ServiceMonitor::new();
    let services = service_monitor.get_services();
    let response = ListServicesResponse { services };
    web::Json(response)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(web::resource("/healthcheck").route(web::post().to(health_check)))
            .service(web::resource("/list").route(web::get().to(list_services)))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}