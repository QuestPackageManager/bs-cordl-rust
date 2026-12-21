use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+HttpMethod")]
cordl_type! {
    #[il2cpp("System.Net.Http", "HttpMethod", feature = "System+Net+Http+HttpMethod")]
    class HttpMethod: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::System::Net::Http::HttpMethod>>,
        }
        fields {
            pub method: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Equals_HttpMethod0(other: __il::Gc<crate::System::Net::Http::HttpMethod>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(method: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(method: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn get_Get() -> __il::Gc<crate::System::Net::Http::HttpMethod>;
            inst fn get_Method() -> __il::Gc<__il::Il2CppString>;
            static fn get_Post() -> __il::Gc<crate::System::Net::Http::HttpMethod>;
            static fn op_Equality(left: __il::Gc<crate::System::Net::Http::HttpMethod>, right: __il::Gc<crate::System::Net::Http::HttpMethod>) -> bool;
        }
    }
}
