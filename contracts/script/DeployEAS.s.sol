// SPDX-License-Identifier: UNLICENSED
pragma solidity ^0.8.27;

import {Script, console} from "forge-std/Script.sol";
import {stdJson} from "forge-std/StdJson.sol";
import {Strings} from "@openzeppelin/contracts/utils/Strings.sol";

import {EAS} from "@ethereum-attestation-service/eas-contracts/contracts/EAS.sol";
import {SchemaRegistry, ISchemaRegistry} from
    "@ethereum-attestation-service/eas-contracts/contracts/SchemaRegistry.sol";
import {ISchemaResolver} from "@ethereum-attestation-service/eas-contracts/contracts/resolver/ISchemaResolver.sol";
import {IWavsServiceManager} from "@wavs/src/eigenlayer/ecdsa/interfaces/IWavsServiceManager.sol";

import {EASAttester} from "../src/eas/EASAttester.sol";
import {AtSchemaResolver} from "../src/eas/AtSchemaResolver.sol";
import {AtProtocolSchema} from "../src/eas/IAtProtocolTypes.sol";

// I took some liberty to borrow it from:
// https://github.com/Lay3rLabs/EN0VA/blob/4c65d3f8ab6c408a7722959cdd26906813e160c1/script/DeployEAS.s.sol
contract DeployEAS is Script {
    using stdJson for string;
    using Strings for address;

    function run(address serviceManager) public {
        require(serviceManager != address(0), "Invalid service manager address");

        vm.startBroadcast();

        console.log("Deploying EAS contracts...");

        string memory _contractsJson = "contracts";
        string memory _schemaJson = "schema";

        SchemaRegistry schemaRegistry = new SchemaRegistry();
        _contractsJson.serialize("SchemaRegistry", address(schemaRegistry).toChecksumHexString());
        console.log("SchemaRegistry deployed at:", address(schemaRegistry));

        EAS eas = new EAS(ISchemaRegistry(address(schemaRegistry)));
        _contractsJson.serialize("EAS", address(eas).toChecksumHexString());
        console.log("EAS deployed at:", address(eas));

        AtSchemaResolver atSchemaResolver = new AtSchemaResolver(eas);
        _contractsJson.serialize("AtSchemaResolver", address(atSchemaResolver).toChecksumHexString());
        console.log("AtSchemaResolver deployed at:", address(atSchemaResolver));

        bytes32 schemaUid = ISchemaRegistry(address(schemaRegistry)).register(
            AtProtocolSchema.SCHEMA,
            ISchemaResolver(address(atSchemaResolver)),
            true
        );
        console.log("Schema registered with UID:", vm.toString(schemaUid));

        EASAttester easAttester = new EASAttester(
            IWavsServiceManager(serviceManager),
            eas
        );
        string memory finalContractsJson = _contractsJson.serialize(
            "EASAttester",
            address(easAttester).toChecksumHexString()
        );
        console.log("EASAttester deployed at:", address(easAttester));

        vm.stopBroadcast();

        _schemaJson.serialize("uid", vm.toString(schemaUid));
        _schemaJson.serialize("definition", AtProtocolSchema.SCHEMA);
        string memory finalSchemaJson = _schemaJson.serialize("resolver", address(atSchemaResolver).toChecksumHexString());

        string memory rootJson = "root";
        rootJson.serialize("addresses", finalContractsJson);
        rootJson = rootJson.serialize("schema", finalSchemaJson);

        if (!vm.exists("deployments/eas")) {
            vm.createDir("deployments/eas", true);
        }
        vm.writeFile("deployments/eas/eas_deploy.json", rootJson);

        console.log("\n=== EAS Deployment Summary ===");
        console.log("SchemaRegistry:", address(schemaRegistry));
        console.log("EAS:", address(eas));
        console.log("AtSchemaResolver:", address(atSchemaResolver));
        console.log("EASAttester:", address(easAttester));
        console.log("Schema UID:", vm.toString(schemaUid));
    }
}
