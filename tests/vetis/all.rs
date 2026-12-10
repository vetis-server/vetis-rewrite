use crate::common::{CA_CERT, VetisConfig};
use caramelo::{
    expect,
    matchers::{eq, truthy},
};
use deboa::{
    cert::{CertificateExt as _, ContentEncoding},
    request,
};
use deboa_tokio::cert::DeboaCertificate;
use http::Version;
use std::path::Path;
use tokio::fs::read_to_string;
use vetis::{VetisServer as _, VetisTestResult};
#[allow(unused_imports)]
use vetis_flash::FlashHookConfig;
#[allow(unused_imports)]
use vetis_rewrite::path_regex::PathRegexRewriteHookConfig;
use vetis_tokio::Vetis;

#[tokio::test]
async fn test_from_file() -> VetisTestResult<()> {
    let config_path = Path::new("files/public/vetis-rewrite.yaml");
    expect(config_path.exists()).to_be(truthy());

    let file = read_to_string(&config_path)
        .await
        .unwrap();
    let config = serde_yaml_ng::from_str::<VetisConfig>(&file).unwrap();

    let config_clone = config
        .server()
        .clone();

    let mut server = Vetis::from_config(config_clone);
    server
        .start()
        .await?;

    let cert = tokio::fs::read(CA_CERT).await?;
    let client = deboa_tokio::Client::builder()
        .certificate(DeboaCertificate::from_slice(&cert, ContentEncoding::DER))
        .build();

    // Test regex rewrite
    let request = request::get("https://localhost:8443/hello/world")?
        .version(Version::HTTP_2)
        .send_with(&client)
        .await?;

    expect(request.status()).to_be(eq(http::StatusCode::OK));
    expect(
        request
            .text()
            .await?,
    )
    .to_be(eq("Hello VeTiS!"));

    // Test path replace rewrite
    let request = request::get("https://localhost:8443/app/service")?
        .version(Version::HTTP_2)
        .send_with(&client)
        .await?;

    expect(request.status()).to_be(eq(http::StatusCode::OK));
    expect(
        request
            .text()
            .await?,
    )
    .to_be(eq("Well done!"));

    // Test strip prefix rewrite
    let request = request::get("https://localhost:8443/home/service")?
        .version(Version::HTTP_2)
        .send_with(&client)
        .await?;

    expect(request.status()).to_be(eq(http::StatusCode::OK));
    expect(
        request
            .text()
            .await?,
    )
    .to_be(eq("Welcome to Services Portal!"));

    // Test strip suffix rewrite
    let request = request::get("https://localhost:8443/portal/home")?
        .version(Version::HTTP_2)
        .send_with(&client)
        .await?;

    expect(request.status()).to_be(eq(http::StatusCode::OK));
    expect(
        request
            .text()
            .await?,
    )
    .to_be(eq("Welcome to Portal!"));

    server
        .stop()
        .await?;

    Ok(())
}
