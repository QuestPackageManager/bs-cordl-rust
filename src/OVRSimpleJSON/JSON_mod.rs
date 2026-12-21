use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSimpleJSON+JSON")]
cordl_type! {
    #[il2cpp("OVRSimpleJSON", "JSON", feature = "OVRSimpleJSON+JSON")]
    class JSON: __il::Il2CppObject {
        methods {
            static fn Parse(aJSON: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::OVRSimpleJSON::JSONNode>;
        }
    }
}
