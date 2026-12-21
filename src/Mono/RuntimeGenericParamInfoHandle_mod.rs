use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+RuntimeGenericParamInfoHandle")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeGenericParamInfoHandle", feature = "Mono+RuntimeGenericParamInfoHandle")]
    struct RuntimeGenericParamInfoHandle {
        fields {
            pub value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn GetConstraints() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            inst fn GetConstraintsCount() -> i32;
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_Attributes() -> crate::System::Reflection::GenericParameterAttributes;
            inst fn get_Constraints() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
        }
    }
}
