use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+FeatureAsyncInstaller")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "FeatureAsyncInstaller", feature = "BGLib+AppFlow+Initialization+FeatureAsyncInstaller")]
    class FeatureAsyncInstaller: crate::BGLib::AppFlow::Initialization::AddressablesAsyncInstaller_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>, marker = UnityObject {
        consts {
            kFeatureAsyncInstallerLabel: &'static str = "FeatureInstaller";
        }
        methods {
            virtual(9) fn InstallBindings();
            virtual(13) fn LoadResourcesBeforeInstall(scriptableObjectInstallers: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
