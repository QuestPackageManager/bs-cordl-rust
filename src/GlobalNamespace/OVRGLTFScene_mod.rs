use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRGLTFScene")]
cordl_type! {
    #[il2cpp("", "OVRGLTFScene", feature = "OVRGLTFScene")]
    struct OVRGLTFScene {
        fields {
            pub root: __il::Gc<crate::UnityEngine::GameObject>,
            pub animationNodes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::OVRGLTFInputNode, __il::Gc<crate::GlobalNamespace::OVRGLTFAnimatinonNode>>>,
            pub animationNodeLookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::OVRGLTFAnimatinonNode>>>>>,
            pub morphTargetHandlers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::OVRGLTFAnimationNodeMorphTargetHandler>>>,
        }
    }
}
