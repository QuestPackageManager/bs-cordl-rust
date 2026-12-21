use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriBuilder")]
cordl_type! {
    #[il2cpp("System", "UriBuilder", feature = "System+UriBuilder")]
    class UriBuilder: __il::Il2CppObject {
        fields {
            pub _changed: bool,
            pub _fragment: __il::Gc<__il::Il2CppString>,
            pub _host: __il::Gc<__il::Il2CppString>,
            pub _password: __il::Gc<__il::Il2CppString>,
            pub _path: __il::Gc<__il::Il2CppString>,
            pub _port: i32,
            pub _query: __il::Gc<__il::Il2CppString>,
            pub _scheme: __il::Gc<__il::Il2CppString>,
            pub _schemeDelimiter: __il::Gc<__il::Il2CppString>,
            pub _uri: __il::Gc<crate::System::Uri>,
            pub _username: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals(rparam: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn Init(uri: __il::Gc<crate::System::Uri>);
            ctor fn New_0();
            ctor fn New_Il2CppString1(uri: __il::Gc<__il::Il2CppString>);
            ctor fn New_Uri2(uri: __il::Gc<crate::System::Uri>);
            inst fn SetFieldsFromUri(uri: __il::Gc<crate::System::Uri>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(uri: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Uri2(uri: __il::Gc<crate::System::Uri>) = ".ctor";
            inst fn get_Uri() -> __il::Gc<crate::System::Uri>;
            inst fn set_Host(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Path(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Port(value: i32);
            inst fn set_Query(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Scheme(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
