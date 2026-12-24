use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Serialization+IValueProvider")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Serialization", "IValueProvider", feature = "Newtonsoft+Json+Serialization+IValueProvider")]
    interface IValueProvider, contract = IValueProvider_Methods {
        methods {
            virtual(1) fn GetValue(target: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn SetValue(target: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
