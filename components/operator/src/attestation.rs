use alloy_primitives::{Address, FixedBytes, U256};
use alloy_sol_types::SolValue;
use anyhow::Result;

use crate::wavs::operator::output::WasmResponse;

pub mod eas {
    use alloy_sol_types::sol;

    sol!(
        #[sol(rpc)]
        #[derive(Debug)]
        "../../../contracts/node_modules/@ethereum-attestation-service/eas-contracts/contracts/IEAS.sol"
    );
}

pub mod at_types {
    use alloy_sol_types::sol;

    sol!(
        #[derive(Debug)]
        "../../../contracts/src/eas/IAtProtocolTypes.sol"
    );
}

pub struct ReplyData {
    pub author_did: String,
    pub reply_text: String,
    pub reply_uri: String,
    pub parent_post_uri: String,
    pub timestamp: u64,
}

pub fn build_attestation_payload(
    reply: ReplyData,
    schema_uid: FixedBytes<32>,
) -> Result<WasmResponse> {
    let attestation_data = at_types::IAtProtocolTypes::AtProtocolAttestationData {
        did: reply.author_did,
        post: reply.reply_text,
        replyUri: reply.reply_uri.clone(),
        parentPostUri: reply.parent_post_uri,
        timestamp: reply.timestamp,
    };

    let request = eas::IEAS::AttestationRequest {
        schema: schema_uid,
        data: eas::IEAS::AttestationRequestData {
            recipient: Address::ZERO,
            expirationTime: 0,
            revocable: true,
            refUID: FixedBytes::ZERO,
            data: attestation_data.abi_encode().into(),
            value: U256::ZERO,
        },
    };

    Ok(WasmResponse {
        payload: request.abi_encode(),
        ordering: None,
        event_id_salt: Some(reply.reply_uri.into_bytes()),
    })
}
