use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriParser")]
cordl_type! {
    #[il2cpp("System", "UriParser", feature = "System+UriParser")]
    class UriParser: __il::Il2CppObject, contract = UriParser_Methods {
        fields {
            pub m_Flags: crate::System::UriSyntaxFlags,
            pub m_UpdatableFlags: crate::System::UriSyntaxFlags,
            pub m_UpdatableFlagsUsed: bool,
            pub m_Port: i32,
            pub m_Scheme: __il::Gc<__il::Il2CppString>,
        }
        consts {
            FtpSyntaxFlags: i32 = 367005533i32;
            GopherSyntaxFlags: i32 = 337645405i32;
            LdapSyntaxFlags: i32 = 337645565i32;
            MailtoSyntaxFlags: i32 = 335564796i32;
            NetPipeSyntaxFlags: i32 = 400559729i32;
            NetTcpSyntaxFlags: i32 = 400559737i32;
            NewsSyntaxFlags: i32 = 268435536i32;
            NntpSyntaxFlags: i32 = 337645405i32;
            NoDefaultPort: i32 = -1i32;
            SchemeOnlyFlags: crate::System::UriSyntaxFlags = <crate::System::UriSyntaxFlags>::MayHavePath;
            TelnetSyntaxFlags: i32 = 337645405i32;
            UnknownV1SyntaxFlags: i32 = 351342590i32;
            VsmacrosSyntaxFlags: i32 = 399519697i32;
            c_InitialTableSize: i32 = 25i32;
            c_MaxCapacity: i32 = 512i32;
            c_UpdatableFlags: crate::System::UriSyntaxFlags = <crate::System::UriSyntaxFlags>::UnEscapeDotsAndSlashes;
        }
        types {
            #[cfg(feature = "System+UriParser+BuiltInUriParser")]
            pub BuiltInUriParser = crate::System::UriParser_BuiltInUriParser;
            #[cfg(feature = "System+UriParser+UriQuirksVersion")]
            pub UriQuirksVersion = crate::System::UriParser_UriQuirksVersion;
        }
        methods {
            static fn FindOrFetchAsUnknownV1Syntax(lwrCaseScheme: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::UriParser>;
            virtual(8) fn GetComponents(uri: __il::Gc<crate::System::Uri>, components: crate::System::UriComponents, format: crate::System::UriFormat) -> __il::Gc<__il::Il2CppString>;
            static fn GetSyntax(lwrCaseScheme: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::UriParser>;
            inst fn InFact(flags: crate::System::UriSyntaxFlags) -> bool;
            virtual(5) fn InitializeAndValidate(uri: __il::Gc<crate::System::Uri>, parsingError: __il::ByRefMut<__il::Gc<crate::System::UriFormatException>>);
            inst fn InternalGetComponents(thisUri: __il::Gc<crate::System::Uri>, uriComponents: crate::System::UriComponents, uriFormat: crate::System::UriFormat) -> __il::Gc<__il::Il2CppString>;
            inst fn InternalIsBaseOf(thisBaseUri: __il::Gc<crate::System::Uri>, uriLink: __il::Gc<crate::System::Uri>) -> bool;
            inst fn InternalIsWellFormedOriginalString(thisUri: __il::Gc<crate::System::Uri>) -> bool;
            inst fn InternalOnNewUri() -> __il::Gc<crate::System::UriParser>;
            inst fn InternalResolve(thisBaseUri: __il::Gc<crate::System::Uri>, uriLink: __il::Gc<crate::System::Uri>, parsingError: __il::ByRefMut<__il::Gc<crate::System::UriFormatException>>) -> __il::Gc<__il::Il2CppString>;
            inst fn InternalValidate(thisUri: __il::Gc<crate::System::Uri>, parsingError: __il::ByRefMut<__il::Gc<crate::System::UriFormatException>>);
            inst fn IsAllSet(flags: crate::System::UriSyntaxFlags) -> bool;
            virtual(7) fn IsBaseOf(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<crate::System::Uri>) -> bool;
            inst fn IsFullMatch(flags: crate::System::UriSyntaxFlags, expected: crate::System::UriSyntaxFlags) -> bool;
            virtual(9) fn IsWellFormedOriginalString(uri: __il::Gc<crate::System::Uri>) -> bool;
            ctor fn New_0();
            ctor fn New_UriSyntaxFlags1(flags: crate::System::UriSyntaxFlags);
            inst fn NotAny(flags: crate::System::UriSyntaxFlags) -> bool;
            virtual(4) fn OnNewUri() -> __il::Gc<crate::System::UriParser>;
            virtual(6) fn Resolve(baseUri: __il::Gc<crate::System::Uri>, relativeUri: __il::Gc<crate::System::Uri>, parsingError: __il::ByRefMut<__il::Gc<crate::System::UriFormatException>>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_UriSyntaxFlags1(flags: crate::System::UriSyntaxFlags) = ".ctor";
            inst fn get_DefaultPort() -> i32;
            inst fn get_Flags() -> crate::System::UriSyntaxFlags;
            inst fn get_IsSimple() -> bool;
            inst fn get_SchemeName() -> __il::Gc<__il::Il2CppString>;
            static fn get_ShouldUseLegacyV2Quirks() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+UriParser+UriQuirksVersion")]
cordl_type! {
    #[il2cpp("System", "UriParser/UriQuirksVersion")]
    enum UriParser_UriQuirksVersion: i32 {
        V2 = 2i32,
        V3 = 3i32,
    }
}
