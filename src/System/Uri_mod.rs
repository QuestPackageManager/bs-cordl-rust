use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Uri")]
cordl_type! {
    #[il2cpp("System", "Uri", feature = "System+Uri")]
    class Uri: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_String: __il::Gc<__il::Il2CppString>,
            pub m_originalUnicodeString: __il::Gc<__il::Il2CppString>,
            pub m_Syntax: __il::Gc<crate::System::UriParser>,
            pub m_DnsSafeHost: __il::Gc<__il::Il2CppString>,
            pub m_Flags: crate::System::Uri_Flags,
            pub m_Info: __il::Gc<crate::System::Uri_UriInfo>,
            pub m_iriParsing: bool,
        }
        consts {
            DotNetRelativeOrAbsolute: i32 = 300i32;
            V1ToStringUnescape: i32 = 32767i32;
            c_DummyChar: __il::Il2CppChar = __il::Il2CppChar('\u{ffff}' as u16);
            c_EOL: __il::Il2CppChar = __il::Il2CppChar('\u{fffe}' as u16);
            c_Max16BitUtf8SequenceLength: i32 = 12i32;
            c_MaxUriBufferSize: i32 = 65520i32;
            c_MaxUriSchemeName: i32 = 1024i32;
        }
        types {
            #[cfg(feature = "System+Uri+Check")]
            pub Check = crate::System::Uri_Check;
            #[cfg(feature = "System+Uri+Flags")]
            pub Flags = crate::System::Uri_Flags;
            #[cfg(feature = "System+Uri+MoreInfo")]
            pub MoreInfo = crate::System::Uri_MoreInfo;
            #[cfg(feature = "System+Uri+Offset")]
            pub Offset = crate::System::Uri_Offset;
            #[cfg(feature = "System+Uri+UriInfo")]
            pub UriInfo = crate::System::Uri_UriInfo;
        }
        methods {
            inst fn AllowIdnStatic(syntax: __il::Gc<crate::System::UriParser>, flags: crate::System::Uri_Flags) -> bool;
            static fn CalculateCaseInsensitiveHashCode(text: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn CheckAuthorityHelper(pString: __il::Gc<__il::Il2CppObject>, idx: u16, length: u16, err: __il::ByRefMut<crate::System::ParsingError>, flags: __il::ByRefMut<crate::System::Uri_Flags>, syntax: __il::Gc<crate::System::UriParser>, newHost: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> u16;
            inst fn CheckAuthorityHelperHandleAnyHostIri(pString: __il::Gc<__il::Il2CppObject>, startInput: i32, end: i32, iriParsing: bool, hasUnicode: bool, syntax: __il::Gc<crate::System::UriParser>, flags: __il::ByRefMut<crate::System::Uri_Flags>, newHost: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, err: __il::ByRefMut<crate::System::ParsingError>);
            inst fn CheckAuthorityHelperHandleDnsIri(pString: __il::Gc<__il::Il2CppObject>, start: u16, end: i32, startInput: i32, iriParsing: bool, hasUnicode: bool, syntax: __il::Gc<crate::System::UriParser>, userInfoString: __il::Gc<__il::Il2CppString>, flags: __il::ByRefMut<crate::System::Uri_Flags>, justNormalized: __il::ByRefMut<bool>, newHost: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, err: __il::ByRefMut<crate::System::ParsingError>);
            inst fn CheckCanonical(str: __il::Gc<__il::Il2CppObject>, idx: __il::ByRefMut<u16>, end: u16, delim: __il::Il2CppChar) -> crate::System::Uri_Check;
            static fn CheckForColonInFirstPathSegment(uriString: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CheckForConfigLoad(data: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CheckForEscapedUnreserved(data: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn CheckForUnicode(data: __il::Gc<__il::Il2CppString>) -> bool;
            static fn CheckKnownSchemes(lptr: __il::Gc<__il::Il2CppObject>, nChars: u16, syntax: __il::ByRefMut<__il::Gc<crate::System::UriParser>>) -> bool;
            static fn CheckSchemeName(schemeName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn CheckSchemeSyntax(ptr: __il::Gc<__il::Il2CppObject>, length: u16, syntax: __il::ByRefMut<__il::Gc<crate::System::UriParser>>) -> crate::System::ParsingError;
            static fn CombineUri(basePart: __il::Gc<crate::System::Uri>, relativePart: __il::Gc<__il::Il2CppString>, uriFormat: crate::System::UriFormat) -> __il::Gc<__il::Il2CppString>;
            static fn Compress(dest: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: u16, destLength: __il::ByRefMut<i32>, syntax: __il::Gc<crate::System::UriParser>) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            static fn CreateHelper(uriString: __il::Gc<__il::Il2CppString>, dontEscape: bool, uriKind: crate::System::UriKind, e: __il::ByRefMut<__il::Gc<crate::System::UriFormatException>>) -> __il::Gc<crate::System::Uri>;
            inst fn CreateHostString();
            static fn CreateHostStringHelper(str: __il::Gc<__il::Il2CppString>, idx: u16, end: u16, flags: __il::ByRefMut<crate::System::Uri_Flags>, scopeId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppString>;
            inst fn CreateThis(uri: __il::Gc<__il::Il2CppString>, dontEscape: bool, uriKind: crate::System::UriKind);
            inst fn CreateThisFromUri(otherUri: __il::Gc<crate::System::Uri>);
            inst fn CreateUri(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<__il::Il2CppString>, dontEscape: bool);
            inst fn CreateUriInfo(cF: crate::System::Uri_Flags);
            inst fn EnsureHostString(allowDnsOptimization: bool);
            inst fn EnsureParseRemaining();
            inst fn EnsureUriInfo() -> __il::Gc<crate::System::Uri_UriInfo>;
            virtual(0) fn Equals(comparand: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn EscapeDataString(stringToEscape: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn EscapeUnescapeIri(input: __il::Gc<__il::Il2CppString>, start: i32, end: i32, component: crate::System::UriComponents) -> __il::Gc<__il::Il2CppString>;
            static fn EscapeUriString(stringToEscape: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn FindEndOfComponent_Il2CppObject1(str: __il::Gc<__il::Il2CppObject>, idx: __il::ByRefMut<u16>, end: u16, delim: __il::Il2CppChar) = "FindEndOfComponent";
            inst fn FindEndOfComponent_Il2CppString0(input: __il::Gc<__il::Il2CppString>, idx: __il::ByRefMut<u16>, end: u16, delim: __il::Il2CppChar) = "FindEndOfComponent";
            static fn FromHex(digit: __il::Il2CppChar) -> i32;
            inst fn GetCanonicalPath(dest: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, pos: __il::ByRefMut<i32>, formatAs: crate::System::UriFormat) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            static fn GetCombinedString(baseUri: __il::Gc<crate::System::Uri>, relativeStr: __il::Gc<__il::Il2CppString>, dontEscape: bool, result: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> crate::System::ParsingError;
            inst fn GetComponents(components: crate::System::UriComponents, format: crate::System::UriFormat) -> __il::Gc<__il::Il2CppString>;
            inst fn GetComponentsHelper(uriComponents: crate::System::UriComponents, uriFormat: crate::System::UriFormat) -> __il::Gc<__il::Il2CppString>;
            inst fn GetEscapedParts(uriParts: crate::System::UriComponents) -> __il::Gc<__il::Il2CppString>;
            static fn GetException(err: crate::System::ParsingError) -> __il::Gc<crate::System::UriFormatException>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetHostViaCustomSyntax();
            inst fn GetLocalPath() -> __il::Gc<__il::Il2CppString>;
            inst fn GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetParts(uriParts: crate::System::UriComponents, formatAs: crate::System::UriFormat) -> __il::Gc<__il::Il2CppString>;
            inst fn GetRelativeSerializationString(format: crate::System::UriFormat) -> __il::Gc<__il::Il2CppString>;
            inst fn GetUnescapedParts(uriParts: crate::System::UriComponents, formatAs: crate::System::UriFormat) -> __il::Gc<__il::Il2CppString>;
            inst fn GetUriPartsFromUserString(uriParts: crate::System::UriComponents) -> __il::Gc<__il::Il2CppString>;
            static fn HexEscape(character: __il::Il2CppChar) -> __il::Gc<__il::Il2CppString>;
            inst fn InFact(flags: crate::System::Uri_Flags) -> bool;
            inst fn InitializeUri(err: crate::System::ParsingError, uriKind: crate::System::UriKind, e: __il::ByRefMut<__il::Gc<crate::System::UriFormatException>>);
            static fn InitializeUriConfig();
            static fn InternalEscapeString(rawString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn InternalIsWellFormedOriginalString() -> bool;
            static fn IriParsingStatic(syntax: __il::Gc<crate::System::UriParser>) -> bool;
            static fn IsAsciiLetter(character: __il::Il2CppChar) -> bool;
            static fn IsAsciiLetterOrDigit(character: __il::Il2CppChar) -> bool;
            inst fn IsBaseOf(uri: __il::Gc<crate::System::Uri>) -> bool;
            inst fn IsBaseOfHelper(uriLink: __il::Gc<crate::System::Uri>) -> bool;
            static fn IsBidiControlCharacter(ch: __il::Il2CppChar) -> bool;
            static fn IsGenDelim(ch: __il::Il2CppChar) -> bool;
            static fn IsHexDigit(character: __il::Il2CppChar) -> bool;
            inst fn IsIntranet(schemeHost: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsLWS(ch: __il::Il2CppChar) -> bool;
            inst fn IsWellFormedOriginalString() -> bool;
            static fn IsWellFormedUriString(uriString: __il::Gc<__il::Il2CppString>, uriKind: crate::System::UriKind) -> bool;
            ctor fn New_Il2CppString0(uriString: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_UriKind1(uriString: __il::Gc<__il::Il2CppString>, uriKind: crate::System::UriKind);
            ctor fn New_SerializationInfo_StreamingContext4(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_Uri_Flags_UriParser_Il2CppString5(flags: crate::System::Uri_Flags, uriParser: __il::Gc<crate::System::UriParser>, uri: __il::Gc<__il::Il2CppString>);
            ctor fn New_Uri_Il2CppString2(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<__il::Il2CppString>);
            ctor fn New_Uri_Uri3(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<crate::System::Uri>);
            inst fn NotAny(flags: crate::System::Uri_Flags) -> bool;
            inst fn ParseMinimal() -> __il::Gc<crate::System::UriFormatException>;
            inst fn ParseRemaining();
            static fn ParseScheme(uriString: __il::Gc<__il::Il2CppString>, flags: __il::ByRefMut<crate::System::Uri_Flags>, syntax: __il::ByRefMut<__il::Gc<crate::System::UriParser>>) -> crate::System::ParsingError;
            static fn ParseSchemeCheckImplicitFile(uriString: __il::Gc<__il::Il2CppObject>, length: u16, err: __il::ByRefMut<crate::System::ParsingError>, flags: __il::ByRefMut<crate::System::Uri_Flags>, syntax: __il::ByRefMut<__il::Gc<crate::System::UriParser>>) -> u16;
            inst fn PrivateParseMinimal() -> crate::System::ParsingError;
            inst fn PrivateParseMinimalIri(newHost: __il::Gc<__il::Il2CppString>, idx: u16);
            inst fn ReCreateParts(parts: crate::System::UriComponents, nonCanonical: u16, formatAs: crate::System::UriFormat) -> __il::Gc<__il::Il2CppString>;
            static fn ResolveHelper(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<crate::System::Uri>, newUriString: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, userEscaped: __il::ByRefMut<bool>, e: __il::ByRefMut<__il::Gc<crate::System::UriFormatException>>) -> __il::Gc<crate::System::Uri>;
            inst fn SetUserDrivenParsing();
            static fn StaticInFact(allFlags: crate::System::Uri_Flags, checkFlags: crate::System::Uri_Flags) -> bool;
            static fn StaticIsFile(syntax: __il::Gc<crate::System::UriParser>) -> bool;
            static fn StaticNotAny(allFlags: crate::System::Uri_Flags, checkFlags: crate::System::Uri_Flags) -> bool;
            static fn StripBidiControlCharacter(strToClean: __il::Gc<__il::Il2CppObject>, start: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryCreate_Il2CppString_UriKind0(uriString: __il::Gc<__il::Il2CppString>, uriKind: crate::System::UriKind, result: __il::ByRefMut<__il::Gc<crate::System::Uri>>) -> bool = "TryCreate";
            static fn TryCreate_Uri_Il2CppString1(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<__il::Gc<crate::System::Uri>>) -> bool = "TryCreate";
            static fn TryCreate_Uri_Uri2(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<crate::System::Uri>, result: __il::ByRefMut<__il::Gc<crate::System::Uri>>) -> bool = "TryCreate";
            static fn UnescapeDataString(stringToUnescape: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn UnescapeOnly(pch: __il::Gc<__il::Il2CppObject>, start: i32, end: __il::ByRefMut<i32>, ch1: __il::Il2CppChar, ch2: __il::Il2CppChar, ch3: __il::Il2CppChar);
            inst fn _ctor_Il2CppString0(uriString: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_UriKind1(uriString: __il::Gc<__il::Il2CppString>, uriKind: crate::System::UriKind) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext4(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn _ctor_Uri_Flags_UriParser_Il2CppString5(flags: crate::System::Uri_Flags, uriParser: __il::Gc<crate::System::UriParser>, uri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Uri_Il2CppString2(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Uri_Uri3(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<crate::System::Uri>) = ".ctor";
            inst fn get_AbsolutePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_AbsoluteUri() -> __il::Gc<__il::Il2CppString>;
            inst fn get_AllowIdn() -> bool;
            inst fn get_Authority() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DnsSafeHost() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Fragment() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HasAuthority() -> bool;
            inst fn get_Host() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HostNameType() -> crate::System::UriHostNameType;
            inst fn get_HostType() -> crate::System::Uri_Flags;
            static fn get_InitializeLock() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_IsAbsoluteUri() -> bool;
            inst fn get_IsDefaultPort() -> bool;
            inst fn get_IsDosPath() -> bool;
            inst fn get_IsFile() -> bool;
            inst fn get_IsImplicitFile() -> bool;
            inst fn get_IsLoopback() -> bool;
            inst fn get_IsNotAbsoluteUri() -> bool;
            inst fn get_IsUnc() -> bool;
            inst fn get_IsUncOrDosPath() -> bool;
            inst fn get_IsUncPath() -> bool;
            inst fn get_LocalPath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_OriginalString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_OriginalStringSwitched() -> bool;
            inst fn get_PathAndQuery() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Port() -> i32;
            inst fn get_PrivateAbsolutePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Query() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Scheme() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SecuredPathIndex() -> u16;
            inst fn get_Segments() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn get_Syntax() -> __il::Gc<crate::System::UriParser>;
            inst fn get_UserDrivenParsing() -> bool;
            inst fn get_UserEscaped() -> bool;
            inst fn get_UserInfo() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(uri1: __il::Gc<crate::System::Uri>, uri2: __il::Gc<crate::System::Uri>) -> bool;
            static fn op_Inequality(uri1: __il::Gc<crate::System::Uri>, uri2: __il::Gc<crate::System::Uri>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Uri+Check")]
cordl_type! {
    #[il2cpp("System", "Uri/Check")]
    enum Uri_Check: i32 {
        None = 0i32,
        EscapedCanonical = 1i32,
        DisplayCanonical = 2i32,
        DotSlashAttn = 4i32,
        FoundNonAscii = 8i32,
        BackslashInPath = 16i32,
        ReservedFound = 32i32,
        NotIriCanonical = 64i32,
        DotSlashEscaped = 128i32,
    }
}
#[cfg(feature = "cordl_class_System+Uri+Flags")]
cordl_type! {
    #[il2cpp("System", "Uri/Flags")]
    enum Uri_Flags: u64 {
        HostNotParsed = 0u64,
        SchemeNotCanonical = 1u64,
        UserNotCanonical = 2u64,
        HostNotCanonical = 4u64,
        PortNotCanonical = 8u64,
        PathNotCanonical = 16u64,
        QueryNotCanonical = 32u64,
        FragmentNotCanonical = 64u64,
        CannotDisplayCanonical = 127u64,
        E_UserNotCanonical = 128u64,
        E_HostNotCanonical = 256u64,
        E_PortNotCanonical = 512u64,
        E_PathNotCanonical = 1024u64,
        E_QueryNotCanonical = 2048u64,
        E_FragmentNotCanonical = 4096u64,
        E_CannotDisplayCanonical = 8064u64,
        ShouldBeCompressed = 8192u64,
        FirstSlashAbsent = 16384u64,
        BackslashInPath = 32768u64,
        IndexMask = 65535u64,
        IPv6HostType = 65536u64,
        IPv4HostType = 131072u64,
        DnsHostType = 196608u64,
        UncHostType = 262144u64,
        BasicHostType = 327680u64,
        UnusedHostType = 393216u64,
        HostTypeMask = 458752u64,
        UserEscaped = 524288u64,
        AuthorityFound = 1048576u64,
        HasUserInfo = 2097152u64,
        LoopbackHost = 4194304u64,
        NotDefaultPort = 8388608u64,
        UserDrivenParsing = 16777216u64,
        CanonicalDnsHost = 33554432u64,
        ErrorOrParsingRecursion = 67108864u64,
        DosPath = 134217728u64,
        UncPath = 268435456u64,
        ImplicitFile = 536870912u64,
        MinimalUriInfoSet = 1073741824u64,
        AllUriInfoSet = 2147483648u64,
        IdnHost = 4294967296u64,
        HasUnicode = 8589934592u64,
        HostUnicodeNormalized = 17179869184u64,
        RestUnicodeNormalized = 34359738368u64,
        UnicodeHost = 68719476736u64,
        IntranetUri = 137438953472u64,
        UseOrigUncdStrOffset = 274877906944u64,
        UserIriCanonical = 549755813888u64,
        PathIriCanonical = 1099511627776u64,
        QueryIriCanonical = 2199023255552u64,
        FragmentIriCanonical = 4398046511104u64,
        IriCanonical = 8246337208320u64,
        CompressedSlashes = 17592186044416u64,
        ;
        Zero = HostNotParsed,
        UnknownHostType = HostTypeMask,
    }
}
#[cfg(feature = "cordl_class_System+Uri+MoreInfo")]
cordl_type! {
    #[il2cpp("System", "Uri/MoreInfo", feature = "System+Uri+MoreInfo")]
    class Uri_MoreInfo: __il::Il2CppObject {
        fields {
            pub Path: __il::Gc<__il::Il2CppString>,
            pub Query: __il::Gc<__il::Il2CppString>,
            pub Fragment: __il::Gc<__il::Il2CppString>,
            pub AbsoluteUri: __il::Gc<__il::Il2CppString>,
            pub Hash: i32,
            pub RemoteUrl: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Uri+Offset")]
cordl_type! {
    #[il2cpp("System", "Uri/Offset", feature = "System+Uri+Offset")]
    struct Uri_Offset, packed = 1 {
        fields {
            pub Scheme: u16,
            pub User: u16,
            pub Host: u16,
            pub PortValue: u16,
            pub Path: u16,
            pub Query: u16,
            pub Fragment: u16,
            pub End: u16,
        }
    }
}
#[cfg(feature = "cordl_class_System+Uri+UriInfo")]
cordl_type! {
    #[il2cpp("System", "Uri/UriInfo", feature = "System+Uri+UriInfo")]
    class Uri_UriInfo: __il::Il2CppObject {
        fields {
            pub Host: __il::Gc<__il::Il2CppString>,
            pub ScopeId: __il::Gc<__il::Il2CppString>,
            pub String: __il::Gc<__il::Il2CppString>,
            pub Offset: crate::System::Uri_Offset,
            pub DnsSafeHost: __il::Gc<__il::Il2CppString>,
            pub MoreInfo: __il::Gc<crate::System::Uri_MoreInfo>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
