use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ParameterModifier")]
cordl_type! {
    #[il2cpp("System.Reflection", "ParameterModifier", feature = "System+Reflection+ParameterModifier")]
    struct ParameterModifier {
        fields {
            pub _byRef: __il::Gc<__il::Il2CppArray<bool>>,
        }
    }
}
