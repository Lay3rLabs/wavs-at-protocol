use alloy_primitives::{Address, FixedBytes, U256};
use alloy_sol_types::{sol, SolValue};
use anyhow::Result;

use crate::wavs::operator::output::WasmResponse;

// https://github.com/ethereum-attestation-service/eas-contracts/blob/9c5ffa8b4c79e78361e1b3526257a7945dde0d61/contracts/IEAS.sol#L9-L17
sol! {
    struct AttestationRequestData {
        address recipient;
        uint64 expirationTime;
        bool revocable;
        bytes32 refUID;
        bytes data;
        uint256 value;
    }

    struct AttestationRequest {
        bytes32 schema;
        AttestationRequestData data;
    }
}

sol!("../../contracts/src/eas/IAtProtocolTypes.sol");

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
    let attestation_data = IAtProtocolTypes::AtProtocolAttestationData {
        did: reply.author_did,
        post: reply.reply_text,
        replyUri: reply.reply_uri.clone(),
        parentPostUri: reply.parent_post_uri,
        timestamp: reply.timestamp,
    };

    let request = AttestationRequest {
        schema: schema_uid,
        data: AttestationRequestData {
            recipient: Address::ZERO,
            expirationTime: 0,
            revocable: true,
            refUID: FixedBytes::ZERO,
            data: attestation_data.abi_encode_params().into(),
            value: U256::ZERO,
        },
    };

    Ok(WasmResponse {
        payload: request.abi_encode(),
        ordering: None,
        event_id_salt: Some(reply.reply_uri.into_bytes()),
    })
}
