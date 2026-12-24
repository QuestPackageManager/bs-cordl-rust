use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+TypeInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "TypeInfo", feature = "System+Reflection+TypeInfo")]
    class TypeInfo: crate::System::Type, contract = TypeInfo_Methods {
        implements {
            crate::System::Reflection::IReflectableType,
        }
        methods {
            ctor fn New();
            inst fn System_Reflection_IReflectableType_GetTypeInfo() -> __il::Gc<crate::System::Reflection::TypeInfo> = "System.Reflection.IReflectableType.GetTypeInfo";
            inst fn _ctor() = ".ctor";
            virtual(138) fn get_ImplementedInterfaces() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
        }
    }
}
