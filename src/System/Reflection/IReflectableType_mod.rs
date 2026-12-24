use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+IReflectableType")]
cordl_type! {
    #[il2cpp("System.Reflection", "IReflectableType", feature = "System+Reflection+IReflectableType")]
    interface IReflectableType, contract = IReflectableType_Methods {
        methods {
            virtual(0) fn GetTypeInfo() -> __il::Gc<crate::System::Reflection::TypeInfo>;
        }
    }
}
