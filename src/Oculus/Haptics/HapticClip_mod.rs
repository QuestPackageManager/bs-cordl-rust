use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Haptics+HapticClip")]
cordl_type! {
    #[il2cpp("Oculus.Haptics", "HapticClip", feature = "Oculus+Haptics+HapticClip")]
    class HapticClip: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub json: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
