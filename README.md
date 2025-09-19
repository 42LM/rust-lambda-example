# lambda-example
Rust lambda example.

## Test
Test the actual Lambda function locally using AWS Lambda by using the official AWS Lambda Rust runtime as base image.

Get up and running:
```sh
docker compose up -d
```

Make a request:
```sh
curl -X POST "http://localhost:9000/2015-03-31/functions/function/invocations" -d '{"httpMethod": "GET", "path": "/", "headers": {}, "body": null}'
```

Check the docker container logs:
```sh
19 Sep 2025 06:10:23,939 [INFO] (rapid) INVOKE START(requestId: d4907976-cd85-4431-bae4-50de336c5db9)

EVENT: LambdaEvent {
payload: Object {
"body": Null,
"headers": Object {},
"httpMethod": String("GET"),
"path": String("/"),
},
context: Context {
request_id: "d4907976-cd85-4431-bae4-50de336c5db9",
deadline: 1758262523934,
invoked_function_arn: "arn:aws:lambda:us-east-1:012345678912:function:test_function",
xray_trace_id: None,
client_context: None,
identity: None,
env_config: Config {
function_name: "test_function",
memory: 3008,
version: "$LATEST",
log_stream: "$LATEST",
log_group: "/aws/lambda/Functions",
},
},
}
200 -- GET /

19 Sep 2025 06:10:23,941 [INFO] (rapid) INVOKE RTDONE(status: success, produced bytes: 0, duration: 2.069000ms)
END RequestId: d4907976-cd85-4431-bae4-50de336c5db9
REPORT RequestId: d4907976-cd85-4431-bae4-50de336c5db9 Init Duration: 0.11 ms Duration: 7.53 ms Billed Duration: 8 ms Memory Size: 3008 MB Max Memory Used: 3008 MB
```
