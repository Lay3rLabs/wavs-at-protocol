// SPDX-License-Identifier: GPL-3.0-only
pragma solidity 0.8.27;

import {IEAS, AttestationRequest} from "@ethereum-attestation-service/eas-contracts/contracts/IEAS.sol";
import {IWavsServiceHandler} from "@wavs/src/eigenlayer/ecdsa/interfaces/IWavsServiceHandler.sol";
import {IWavsServiceManager} from "@wavs/src/eigenlayer/ecdsa/interfaces/IWavsServiceManager.sol";
import {IAtProtocolTypes} from "./IAtProtocolTypes.sol";

/// @title EASAttester
/// @notice Receives WAVS component outputs and creates EAS attestations
contract EASAttester is IWavsServiceHandler {
    /// @notice service manager for signature validation
    IWavsServiceManager public immutable serviceManager;

    /// @notice EAS contract for creating attestations
    IEAS public immutable eas;

    /// @notice which event IDs have been processed for replay protection
    mapping(bytes32 => bool) public processedEvents;

    /// @notice when an attestation is successfully created
    event AttestationCreated(bytes32 indexed eventId, bytes32 indexed uid, address indexed recipient);
    /// @notice when a duplicate event is rejected
    event EventAlreadyProcessed(bytes32 indexed eventId);

    error EventAlreadySeen();
    error InvalidServiceManager();
    error InvalidEAS();

    constructor(IWavsServiceManager _serviceManager, IEAS _eas) {
        if (address(_serviceManager) == address(0)) revert InvalidServiceManager();
        if (address(_eas) == address(0)) revert InvalidEAS();

        serviceManager = _serviceManager;
        eas = _eas;
    }

    /// @inheritdoc IWavsServiceHandler
    /// @notice Returns the service manager address
    function getServiceManager() external view returns (address) {
        return address(serviceManager);
    }

    /// @inheritdoc IWavsServiceHandler
    /// @notice Handles signed envelope from WAVS containing EAS attestation request
    function handleSignedEnvelope(Envelope calldata envelope, SignatureData calldata signatureData) external {
        // 1. Validate signatures
        serviceManager.validate(envelope, signatureData);

        // 2. Ensure we didn't see this event ID before
        bytes32 eventId = bytes32(envelope.eventId);
        if (processedEvents[eventId]) {
            emit EventAlreadyProcessed(eventId);
            revert EventAlreadySeen();
        }
        processedEvents[eventId] = true;

        // 3. Decode the EAS attestation
        AttestationRequest memory request = abi.decode(envelope.payload, (AttestationRequest));

        // 4. Call EAS to create the attestation
        bytes32 uid = eas.attest{value: request.data.value}(request);

        emit AttestationCreated(eventId, uid, request.data.recipient);
    }

    receive() external payable {}
}
