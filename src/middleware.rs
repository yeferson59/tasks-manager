use actix_web::{
    Error,
    body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
    middleware::Next,
};

pub async fn timing(
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    let before = std::time::Instant::now();

    let res = next.call(req).await;

    println!("Request took: {:?}", before.elapsed());

    Ok(res?)
}
