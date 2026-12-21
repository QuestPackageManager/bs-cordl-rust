use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRGLTFAnimationNodeMorphTargetHandler")]
cordl_type! {
    #[il2cpp("", "OVRGLTFAnimationNodeMorphTargetHandler", feature = "OVRGLTFAnimationNodeMorphTargetHandler")]
    class OVRGLTFAnimationNodeMorphTargetHandler: __il::Il2CppObject {
        fields {
            pub _meshData: crate::GlobalNamespace::OVRMeshData,
            pub Weights: __il::Gc<__il::Il2CppArray<f32>>,
            pub _modified: bool,
            pub _meshModifiableData: crate::GlobalNamespace::OVRMeshAttributes,
        }
        methods {
            inst fn MarkModified();
            ctor fn New(meshData: crate::GlobalNamespace::OVRMeshData);
            inst fn Update();
            inst fn _ctor(meshData: crate::GlobalNamespace::OVRMeshData) = ".ctor";
        }
    }
}
