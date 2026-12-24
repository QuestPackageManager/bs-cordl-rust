use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+IObjectInitializationDataProvider"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "IObjectInitializationDataProvider", feature = "UnityEngine+ResourceManagement+Util+IObjectInitializationDataProvider")]
    interface IObjectInitializationDataProvider, contract = IObjectInitializationDataProvider_Methods {
        methods {
            virtual(1) fn CreateObjectInitializationData() -> crate::UnityEngine::ResourceManagement::Util::ObjectInitializationData;
            virtual(0) fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
