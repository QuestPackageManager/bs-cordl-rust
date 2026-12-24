use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Motion")]
cordl_type! {
    #[il2cpp("UnityEngine", "Motion", feature = "UnityEngine+Motion")]
    class Motion: crate::UnityEngine::Object, marker = UnityObject {
        fields {
            pub _isAnimatorMotion_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isLooping() -> bool;
            static fn get_isLooping_Injected(_unity_self: crate::System::IntPtr) -> bool;
        }
    }
}
