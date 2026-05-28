use lambda_http::{Request, Response};
use lambda_http::{http::{StatusCode, Method}};
use serde::{Serialize};
use aws_config::BehaviorVersion;
use aws_sdk_dynamodb::{Client as DynamoClient};
use std::collections::HashMap;
use std::env;
use std::string::String;


#[derive(Serialize)]
struct DeployResponse {
    environments: Vec<HashMap<String, String>>,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

/// This is the main body for the function.
/// Write your code inside it.
/// There are some code example in the following URLs:
/// - https://github.com/awslabs/aws-lambda-rust-runtime/tree/main/examples
pub(crate) async fn function_handler(event: Request) -> Result<lambda_http::Response<std::string::String>, Box<dyn std::error::Error>> {
    let path = event.uri().path();
    let method = event.method();

    if method == Method::OPTIONS {
        return Ok(Response::builder()
            .status(StatusCode::OK)
            .header("allow", "POST, OPTIONS")
            .header("access-control-allow-methods", "POST, OPTIONS")
            .header("access-control-allow-headers", "content-type")
            .body("".to_string())?);
    }

    if method != Method::GET || path != "/api/getall" {
        return Ok(Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header("content-type", "application/json")
            .body(serde_json::to_string(&ErrorResponse {
                error: format!("Ruta no encontrada: {} {}", method, path),
            })?)?);
    }

    let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let dynamo_client = DynamoClient::new(&config);
    let table_name = env::var("TABLE_NAME")
        .expect("La variable de entorno TABLE_NAME no está configurada");

    let envs = get_all_environments(&dynamo_client, &table_name).await;

    return Ok(Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header("content-type", "application/json")
        .body(serde_json::to_string(&DeployResponse {
            environments: envs
        })?)?);
}

async fn get_all_environments(
    dynamo_client: &DynamoClient,
    table_name: &str,
) -> Vec<HashMap<String, String>> {
    
    let response = dynamo_client
        .scan()
        .table_name(table_name)
        .send()
        .await
        .expect("Error al obtener entornos!!!");

    // 1. Si 'items' es None, devolvemos un vector vacío de inmediato
    let dynamo_items = match response.items {
        Some(items) => items,
        None => return vec![],
    };

    // 2. Mapeamos manualmente los datos
    let mut formato_limpio = Vec::new();

    for item in dynamo_items {
        let mut mapa_limpio = HashMap::new();

        for (clave, valor_aws) in item {
            // valor_aws es un AttributeValue. Intentamos leerlo como String (.as_s())
            if let Ok(texto) = valor_aws.as_s() {
                // Si es un String de AWS válido, lo clonamos a nuestro nuevo mapa
                mapa_limpio.insert(clave, texto.clone());
            } else {
                // Opcional: ¿Qué pasa si el atributo no es un String? (ej. es un número o booleano)
                // Aquí podrías manejar otros tipos o simplemente ignorarlo
                mapa_limpio.insert(clave, "Tipo no soportado o vacío".to_string());
            }
        }

        formato_limpio.push(mapa_limpio);
    }

    formato_limpio
}