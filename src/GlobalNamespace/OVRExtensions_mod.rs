use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRExtensions")]
cordl_type! {
    #[il2cpp("", "OVRExtensions", feature = "OVRExtensions")]
    class OVRExtensions: __il::Il2CppObject {
        methods {
            static fn ConvertToHMDMatrix34(m: crate::UnityEngine::Matrix4x4) -> crate::OVR::OpenVR::HmdMatrix34_t;
            static fn CopyFrom(gradient: __il::Gc<crate::UnityEngine::Gradient>, otherGradient: __il::Gc<crate::UnityEngine::Gradient>);
            static fn Equals(gradient: __il::Gc<crate::UnityEngine::Gradient>, otherGradient: __il::Gc<crate::UnityEngine::Gradient>) -> bool;
            static fn FindChildRecursive(parent: __il::Gc<crate::UnityEngine::Transform>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Transform>;
            static fn FromColorf(c: crate::GlobalNamespace::OVRPlugin_Colorf) -> crate::UnityEngine::Color;
            static fn FromFlippedXQuatf(q: crate::GlobalNamespace::OVRPlugin_Quatf) -> crate::UnityEngine::Quaternion;
            static fn FromFlippedXVector2f(v: crate::GlobalNamespace::OVRPlugin_Vector2f) -> crate::UnityEngine::Vector2;
            static fn FromFlippedXVector3f(v: crate::GlobalNamespace::OVRPlugin_Vector3f) -> crate::UnityEngine::Vector3;
            static fn FromFlippedZQuatf(q: crate::GlobalNamespace::OVRPlugin_Quatf) -> crate::UnityEngine::Quaternion;
            static fn FromFlippedZVector3f(v: crate::GlobalNamespace::OVRPlugin_Vector3f) -> crate::UnityEngine::Vector3;
            static fn FromOVRPose(t: __il::Gc<crate::UnityEngine::Transform>, pose: crate::GlobalNamespace::OVRPose, isLocal: bool);
            static fn FromQuatf(q: crate::GlobalNamespace::OVRPlugin_Quatf) -> crate::UnityEngine::Quaternion;
            static fn FromSize3f(v: crate::GlobalNamespace::OVRPlugin_Size3f) -> crate::UnityEngine::Vector3;
            static fn FromSizef(v: crate::GlobalNamespace::OVRPlugin_Sizef) -> crate::UnityEngine::Vector2;
            static fn FromVector2f(v: crate::GlobalNamespace::OVRPlugin_Vector2f) -> crate::UnityEngine::Vector2;
            static fn FromVector3f(v: crate::GlobalNamespace::OVRPlugin_Vector3f) -> crate::UnityEngine::Vector3;
            static fn FromVector4f(v: crate::GlobalNamespace::OVRPlugin_Vector4f) -> crate::UnityEngine::Vector4;
            static fn ToColorf(c: crate::UnityEngine::Color) -> crate::GlobalNamespace::OVRPlugin_Colorf;
            static fn ToFlippedXQuatf(q: crate::UnityEngine::Quaternion) -> crate::GlobalNamespace::OVRPlugin_Quatf;
            static fn ToFlippedXVector3f(v: crate::UnityEngine::Vector3) -> crate::GlobalNamespace::OVRPlugin_Vector3f;
            static fn ToFlippedZQuatf(q: crate::UnityEngine::Quaternion) -> crate::GlobalNamespace::OVRPlugin_Quatf;
            static fn ToFlippedZVector3f(v: crate::UnityEngine::Vector3) -> crate::GlobalNamespace::OVRPlugin_Vector3f;
            static fn ToFrustum(f: crate::GlobalNamespace::OVRPlugin_Frustumf) -> crate::GlobalNamespace::OVRTracker_Frustum;
            static fn ToHeadSpacePose_OVRPose0(trackingSpacePose: crate::GlobalNamespace::OVRPose) -> crate::GlobalNamespace::OVRPose = "ToHeadSpacePose";
            static fn ToHeadSpacePose_Transform_Camera1(transform: __il::Gc<crate::UnityEngine::Transform>, camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::GlobalNamespace::OVRPose = "ToHeadSpacePose";
            static fn ToNativeArray<T>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>, allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeArray_1<T>;
            static fn ToNonAlloc<T>(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>) -> crate::GlobalNamespace::OVREnumerable_1<T>;
            static fn ToOVRPose_OVRPlugin_Posef1(p: crate::GlobalNamespace::OVRPlugin_Posef) -> crate::GlobalNamespace::OVRPose = "ToOVRPose";
            static fn ToOVRPose_Transform__cordl_bool0(t: __il::Gc<crate::UnityEngine::Transform>, isLocal: bool) -> crate::GlobalNamespace::OVRPose = "ToOVRPose";
            static fn ToQuatf(q: crate::UnityEngine::Quaternion) -> crate::GlobalNamespace::OVRPlugin_Quatf;
            static fn ToSize3f(v: crate::UnityEngine::Vector3) -> crate::GlobalNamespace::OVRPlugin_Size3f;
            static fn ToSizef(v: crate::UnityEngine::Vector2) -> crate::GlobalNamespace::OVRPlugin_Sizef;
            static fn ToSpaceStorageLocation(storageLocation: crate::GlobalNamespace::OVRSpace_StorageLocation) -> crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation;
            static fn ToTrackingSpacePose(transform: __il::Gc<crate::UnityEngine::Transform>, camera: __il::Gc<crate::UnityEngine::Camera>) -> crate::GlobalNamespace::OVRPose;
            static fn ToVector2f(v: crate::UnityEngine::Vector2) -> crate::GlobalNamespace::OVRPlugin_Vector2f;
            static fn ToVector3f(v: crate::UnityEngine::Vector3) -> crate::GlobalNamespace::OVRPlugin_Vector3f;
            static fn ToVector4f(v: crate::UnityEngine::Vector4) -> crate::GlobalNamespace::OVRPlugin_Vector4f;
            static fn ToWorldSpacePose_Camera1(trackingSpacePose: crate::GlobalNamespace::OVRPose, mainCamera: __il::Gc<crate::UnityEngine::Camera>) -> crate::GlobalNamespace::OVRPose = "ToWorldSpacePose";
            static fn ToWorldSpacePose_OVRPose0(trackingSpacePose: crate::GlobalNamespace::OVRPose) -> crate::GlobalNamespace::OVRPose = "ToWorldSpacePose";
        }
    }
}
