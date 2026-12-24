use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Environments+Definitions+ColorSchemesAsyncInstaller")]
cordl_type! {
    #[il2cpp("Environments.Definitions", "ColorSchemesAsyncInstaller", feature = "Environments+Definitions+ColorSchemesAsyncInstaller")]
    class ColorSchemesAsyncInstaller: crate::BGLib::AppFlow::Initialization::AddressablesAsyncInstaller_1<__il::Gc<crate::GlobalNamespace::ColorSchemeSO>>, marker = UnityObject {
        fields {
            pub _colorSchemes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ColorSchemeSO>>>,
        }
        methods {
            virtual(9) fn InstallBindings();
            virtual(13) fn LoadResourcesBeforeInstall(colorSchemes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::ColorSchemeSO>>>, registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_assetLabelRuntimeKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
