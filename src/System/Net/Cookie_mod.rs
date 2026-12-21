use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Cookie")]
cordl_type! {
    #[il2cpp("System.Net", "Cookie", feature = "System+Net+Cookie")]
    class Cookie: __il::Il2CppObject {
        fields {
            pub m_comment: __il::Gc<__il::Il2CppString>,
            pub m_commentUri: __il::Gc<crate::System::Uri>,
            pub m_cookieVariant: crate::System::Net::CookieVariant,
            pub m_discard: bool,
            pub m_domain: __il::Gc<__il::Il2CppString>,
            pub m_domain_implicit: bool,
            pub m_expires: crate::System::DateTime,
            pub m_name: __il::Gc<__il::Il2CppString>,
            pub m_path: __il::Gc<__il::Il2CppString>,
            pub m_path_implicit: bool,
            pub m_port: __il::Gc<__il::Il2CppString>,
            pub m_port_implicit: bool,
            pub m_port_list: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_secure: bool,
            pub m_httpOnly: bool,
            pub m_timeStamp: crate::System::DateTime,
            pub m_value: __il::Gc<__il::Il2CppString>,
            pub m_version: i32,
            pub m_domainKey: __il::Gc<__il::Il2CppString>,
            pub IsQuotedVersion: bool,
            pub IsQuotedDomain: bool,
        }
        methods {
            static fn DomainCharsTest(name: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(0) fn Equals(comparand: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetComparer() -> __il::Gc<crate::System::Collections::IComparer>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn InternalSetName(value: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsDomainEqualToHost(domain: __il::Gc<__il::Il2CppString>, host: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn VerifySetDefaults(variant: crate::System::Net::CookieVariant, uri: __il::Gc<crate::System::Uri>, isLocalDomain: bool, localDomain: __il::Gc<__il::Il2CppString>, set_default: bool, isThrow: bool) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Comment() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Domain() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DomainKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Expired() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Plain() -> bool;
            inst fn get_Port() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PortList() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_Secure() -> bool;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Variant() -> crate::System::Net::CookieVariant;
            inst fn get_Version() -> i32;
            inst fn get__Domain() -> __il::Gc<__il::Il2CppString>;
            inst fn get__Path() -> __il::Gc<__il::Il2CppString>;
            inst fn get__Port() -> __il::Gc<__il::Il2CppString>;
            inst fn get__Version() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Comment(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CommentUri(value: __il::Gc<crate::System::Uri>);
            inst fn set_Discard(value: bool);
            inst fn set_Domain(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Expires(value: crate::System::DateTime);
            inst fn set_HttpOnly(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Path(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Port(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Secure(value: bool);
            inst fn set_Value(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Version(value: i32);
        }
    }
}
