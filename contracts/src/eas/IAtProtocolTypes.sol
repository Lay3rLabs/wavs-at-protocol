// SPDX-License-Identifier: GPL-3.0-only
pragma solidity 0.8.27;

interface IAtProtocolTypes {
    struct AtProtocolAttestationData {
        string did;
        string post;
        string replyUri;
        string parentPostUri;
        uint64 timestamp;
    }
}

library AtProtocolSchema {
    string internal constant SCHEMA = "string did,string post,string replyUri,string parentPostUri,uint64 timestamp";
}
