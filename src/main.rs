use lambda_runtime::{Error as LambdaError, LambdaEvent, service_fn};
use serde_json::{Value, json};

#[tokio::main]
async fn main() -> Result<(), LambdaError> {
    lambda_runtime::run(service_fn(lambda_handler)).await
}

async fn lambda_handler(event: LambdaEvent<Value>) -> Result<Value, LambdaError> {
    println!("EVENT: {:#?}", event);

    let request = event.into_parts().0;

    // Extract method and path from the Lambda event
    let method = request
        .get("httpMethod")
        .and_then(|v| v.as_str())
        .unwrap_or("GET");
    let path = request.get("path").and_then(|v| v.as_str()).unwrap_or("/");

    println!("200 -- {} {}", method, path);

    // Return a simple OK response in Lambda format
    Ok(json!({
        "statusCode": 200,
        "headers": {
            "Content-Type": "text/plain"
        },
        "body": "OK"
    }))
}
