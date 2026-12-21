use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUITargetAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUITargetAttribute", feature = "UnityEngine+GUITargetAttribute")]
    class GUITargetAttribute: crate::System::Attribute {
        fields {
            pub displayMask: i32,
        }
        methods {
            static fn GetGUITargetAttrValue(klass: __il::Gc<crate::System::Type>, methodName: __il::Gc<__il::Il2CppString>) -> i32;
        }
    }
}
