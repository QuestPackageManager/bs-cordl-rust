use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+IObjectReference")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "IObjectReference", feature = "System+Runtime+Serialization+IObjectReference")]
    interface IObjectReference, contract = IObjectReference_Methods {
        methods {
            virtual(0) fn GetRealObject(context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
