use meshsync_transport::TlsIdentity;
use rcgen::{
    BasicConstraints, CertificateParams, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair,
    KeyUsagePurpose,
};

pub fn test_identities() -> (TlsIdentity, TlsIdentity) {
    let mut ca_params = CertificateParams::new(Vec::default()).expect("CA parameters");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
    ];
    let ca_key = KeyPair::generate().expect("CA key generation");
    let ca_cert = ca_params.self_signed(&ca_key).expect("CA certificate");
    let issuer = Issuer::new(ca_params, ca_key);
    let roots = vec![ca_cert.der().to_vec()];

    fn leaf(issuer: &Issuer<'static, KeyPair>) -> (Vec<u8>, Vec<u8>) {
        let mut params = CertificateParams::new(vec!["localhost".to_owned()])
            .expect("leaf certificate parameters");
        params.extended_key_usages = vec![
            ExtendedKeyUsagePurpose::ServerAuth,
            ExtendedKeyUsagePurpose::ClientAuth,
        ];
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        let key = KeyPair::generate().expect("leaf key generation");
        let certificate = params.signed_by(&key, issuer).expect("leaf certificate");
        (certificate.der().to_vec(), key.serialize_der())
    }

    let (server_cert, server_key) = leaf(&issuer);
    let (client_cert, client_key) = leaf(&issuer);

    let server_identity = TlsIdentity::from_der(vec![server_cert], server_key, roots.clone())
        .expect("server TLS identity");
    let client_identity =
        TlsIdentity::from_der(vec![client_cert], client_key, roots).expect("client TLS identity");

    (server_identity, client_identity)
}
