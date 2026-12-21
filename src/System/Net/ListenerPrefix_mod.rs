use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+ListenerPrefix")]
cordl_type! {
    #[il2cpp("System.Net", "ListenerPrefix", feature = "System+Net+ListenerPrefix")]
    class ListenerPrefix: __il::Il2CppObject {
        fields {
            pub original: __il::Gc<__il::Il2CppString>,
            pub host: __il::Gc<__il::Il2CppString>,
            pub port: u16,
            pub path: __il::Gc<__il::Il2CppString>,
            pub secure: bool,
            pub Listener: __il::Gc<crate::System::Net::HttpListener>,
        }
        methods {
            static fn CheckUri(uri: __il::Gc<__il::Il2CppString>);
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(prefix: __il::Gc<__il::Il2CppString>);
            inst fn Parse(uri: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(prefix: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Host() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Port() -> i32;
            inst fn get_Secure() -> bool;
        }
    }
}
