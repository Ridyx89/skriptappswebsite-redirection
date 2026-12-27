use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};

const CIBLE: &str = "https://web.skript-apps.workers.dev";

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    // on garde le chemin et les paramètres : /apps?x=1 arrive sur CIBLE/apps?x=1
    let chemin = req.uri().path_and_query().map(|p| p.as_str()).unwrap_or("/");
    Ok(Response::builder()
        .status(307)
        .header("Location", format!("{CIBLE}{chemin}"))
        .body(ResponseBody::from(""))?)
}
