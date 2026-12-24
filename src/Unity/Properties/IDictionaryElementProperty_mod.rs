use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+IDictionaryElementProperty")]
cordl_type! {
    #[il2cpp("Unity.Properties", "IDictionaryElementProperty", feature = "Unity+Properties+IDictionaryElementProperty")]
    interface IDictionaryElementProperty, contract = IDictionaryElementProperty_Methods {
        methods {
            virtual(0) fn get_ObjectKey() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
