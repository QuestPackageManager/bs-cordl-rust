use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVREnumExtensions")]
cordl_type! {
    #[il2cpp("", "OVREnumExtensions", feature = "OVREnumExtensions")]
    class OVREnumExtensions: __il::Il2CppObject {
        methods {
            static fn AsHandType_OVRMesh_MeshType1(meshType: crate::GlobalNamespace::OVRMesh_MeshType) -> crate::GlobalNamespace::OVRHand_Hand = "AsHandType";
            static fn AsHandType_OVRSkeleton_SkeletonType0(skeletonType: crate::GlobalNamespace::OVRSkeleton_SkeletonType) -> crate::GlobalNamespace::OVRHand_Hand = "AsHandType";
            static fn AsMeshType_OVRHandSkeletonVersion1(hand: crate::GlobalNamespace::OVRHand_Hand, version: crate::GlobalNamespace::OVRHandSkeletonVersion) -> crate::GlobalNamespace::OVRMesh_MeshType = "AsMeshType";
            static fn AsMeshType_OVRHand_Hand0(hand: crate::GlobalNamespace::OVRHand_Hand) -> crate::GlobalNamespace::OVRMesh_MeshType = "AsMeshType";
            static fn AsSkeletonType_OVRHandSkeletonVersion1(hand: crate::GlobalNamespace::OVRHand_Hand, version: crate::GlobalNamespace::OVRHandSkeletonVersion) -> crate::GlobalNamespace::OVRSkeleton_SkeletonType = "AsSkeletonType";
            static fn AsSkeletonType_OVRHand_Hand0(hand: crate::GlobalNamespace::OVRHand_Hand) -> crate::GlobalNamespace::OVRSkeleton_SkeletonType = "AsSkeletonType";
            static fn IsHand_OVRMesh_MeshType1(meshType: crate::GlobalNamespace::OVRMesh_MeshType) -> bool = "IsHand";
            static fn IsHand_OVRSkeleton_SkeletonType0(skeletonType: crate::GlobalNamespace::OVRSkeleton_SkeletonType) -> bool = "IsHand";
            static fn IsLeft_OVRMesh_MeshType1(_cordl_type: crate::GlobalNamespace::OVRMesh_MeshType) -> bool = "IsLeft";
            static fn IsLeft_OVRSkeleton_SkeletonType0(_cordl_type: crate::GlobalNamespace::OVRSkeleton_SkeletonType) -> bool = "IsLeft";
            static fn IsOVRHandMesh(meshType: crate::GlobalNamespace::OVRMesh_MeshType) -> bool;
            static fn IsOVRHandSkeleton(skeletonType: crate::GlobalNamespace::OVRSkeleton_SkeletonType) -> bool;
            static fn IsOpenXRHandMesh(meshType: crate::GlobalNamespace::OVRMesh_MeshType) -> bool;
            static fn IsOpenXRHandSkeleton(skeletonType: crate::GlobalNamespace::OVRSkeleton_SkeletonType) -> bool;
        }
    }
}
