use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Context")]
cordl_type! {
    #[il2cpp("Zenject", "Context", feature = "Zenject+Context")]
    class Context: crate::UnityEngine::MonoBehaviour, contract = Context_Methods, marker = UnityObject {
        fields {
            pub _scriptableObjectInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>>,
            pub _monoInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::MonoInstaller>>>,
            pub _installerPrefabs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::MonoInstaller>>>,
            pub _normalInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::InstallerBase>>>,
            pub _normalInstallerTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>,
        }
        methods {
            inst fn AddNormalInstaller(installer: __il::Gc<crate::Zenject::InstallerBase>);
            inst fn AddNormalInstallerType(installerType: __il::Gc<crate::System::Type>);
            inst fn CheckInstallerPrefabTypes(installers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::MonoInstaller>>>, installerPrefabs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::MonoInstaller>>>);
            abstract(7) fn GetInjectableMonoBehaviours(components: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            abstract(5) fn GetRootGameObjects() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            virtual(6) fn InstallInstallers_0() = "InstallInstallers";
            inst fn InstallInstallers_List_1_List_1_List_1_List_1_List_1_1(normalInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::InstallerBase>>>, normalInstallerTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>, scriptableObjectInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>>, installers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::MonoInstaller>>>, installerPrefabs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::MonoInstaller>>>) = "InstallInstallers";
            inst fn InstallSceneBindings(injectableMonoBehaviours: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::MonoBehaviour>>>);
            inst fn InstallZenjectBinding(binding: __il::Gc<crate::Zenject::ZenjectBinding>);
            ctor fn New();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_Container() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn get_InstallerPrefabs() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::MonoInstaller>>>;
            inst fn get_Installers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::MonoInstaller>>>;
            inst fn get_NormalInstallerTypes() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            inst fn get_NormalInstallers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::InstallerBase>>>;
            inst fn get_ScriptableObjectInstallers() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>>;
            inst fn set_InstallerPrefabs(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::MonoInstaller>>>);
            inst fn set_Installers(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::MonoInstaller>>>);
            inst fn set_NormalInstallerTypes(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>);
            inst fn set_NormalInstallers(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::InstallerBase>>>);
            inst fn set_ScriptableObjectInstallers(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>>);
        }
    }
}
