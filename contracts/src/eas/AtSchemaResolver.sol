// SPDX-License-Identifier: GPL-3.0-only
pragma solidity 0.8.27;

import {Attestation, IEAS} from "@ethereum-attestation-service/eas-contracts/contracts/IEAS.sol";
import {SchemaResolver} from
    "@ethereum-attestation-service/eas-contracts/contracts/resolver/SchemaResolver.sol";

/// @title AtSchemaResolver
/// @notice Validates attestations containing a DID + post text payload.
contract AtSchemaResolver is SchemaResolver {
    error InvalidAttestation();
    error InvalidRevocation();

    constructor(
        IEAS eas
    ) SchemaResolver(eas) {}

    /// @inheritdoc SchemaResolver
    function onAttest(
        Attestation calldata attestation,
        uint256 /* value */
    ) internal pure override returns (bool) {
        // Decode schema data: (string did, string post, string replyUri, string parentPostUri, uint64 timestamp)
        (
            string memory did,
            string memory postText,
            string memory replyUri,
            string memory parentPostUri,
            uint64 timestamp
        ) = abi.decode(attestation.data, (string, string, string, string, uint64));

        if (bytes(did).length == 0) revert InvalidAttestation();
        if (bytes(postText).length == 0) revert InvalidAttestation();
        if (bytes(replyUri).length == 0) revert InvalidAttestation();
        if (bytes(parentPostUri).length == 0) revert InvalidAttestation();
        if (timestamp == 0) revert InvalidAttestation();

        return true; // accept
    }

    /// @inheritdoc SchemaResolver
    function onRevoke(
        Attestation calldata attestation,
        uint256 /* value */
    ) internal pure override returns (bool) {
        if (attestation.uid == bytes32(0)) revert InvalidRevocation();

        return true;
    }
}
