use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CuttableBySaber")]
cordl_type! {
    #[il2cpp("", "CuttableBySaber", feature = "CuttableBySaber")]
    class CuttableBySaber: crate::UnityEngine::MonoBehaviour, contract = CuttableBySaber_Methods, marker = UnityObject {
        fields {
            pub wasCutBySaberEvent: __il::Gc<crate::GlobalNamespace::CuttableBySaber_WasCutBySaberDelegate>,
        }
        types {
            #[cfg(feature = "CuttableBySaber+WasCutBySaberDelegate")]
            pub WasCutBySaberDelegate = crate::GlobalNamespace::CuttableBySaber_WasCutBySaberDelegate;
        }
        methods {
            inst fn CallWasCutBySaberEvent(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            abstract(7) fn Cut(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_wasCutBySaberEvent(value: __il::Gc<crate::GlobalNamespace::CuttableBySaber_WasCutBySaberDelegate>);
            abstract(4) fn get_canBeCut() -> bool;
            abstract(6) fn get_radius() -> f32;
            inst fn remove_wasCutBySaberEvent(value: __il::Gc<crate::GlobalNamespace::CuttableBySaber_WasCutBySaberDelegate>);
            abstract(5) fn set_canBeCut(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_CuttableBySaber+WasCutBySaberDelegate")]
cordl_type! {
    #[il2cpp("", "CuttableBySaber/WasCutBySaberDelegate", feature = "CuttableBySaber+WasCutBySaberDelegate")]
    class CuttableBySaber_WasCutBySaberDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(saber: __il::Gc<crate::GlobalNamespace::Saber>, cutPoint: crate::UnityEngine::Vector3, orientation: crate::UnityEngine::Quaternion, cutDirVec: crate::UnityEngine::Vector3);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
