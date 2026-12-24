use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BTSCharacterMaterialSwitcher")]
cordl_type! {
    #[il2cpp("", "BTSCharacterMaterialSwitcher", feature = "BTSCharacterMaterialSwitcher")]
    class BTSCharacterMaterialSwitcher: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _rendererMaterialsPairs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BTSCharacterMaterialSwitcher_RendererMaterialsPairs>>>,
        }
        types {
            #[cfg(feature = "BTSCharacterMaterialSwitcher+MaterialPairs")]
            pub MaterialPairs = crate::GlobalNamespace::BTSCharacterMaterialSwitcher_MaterialPairs;
            #[cfg(feature = "BTSCharacterMaterialSwitcher+RendererMaterialsPairs")]
            pub RendererMaterialsPairs = crate::GlobalNamespace::BTSCharacterMaterialSwitcher_RendererMaterialsPairs;
        }
        methods {
            ctor fn New();
            inst fn SwapMaterials(alternative: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BTSCharacterMaterialSwitcher+MaterialPairs")]
cordl_type! {
    #[il2cpp("", "BTSCharacterMaterialSwitcher/MaterialPairs", feature = "BTSCharacterMaterialSwitcher+MaterialPairs")]
    class BTSCharacterMaterialSwitcher_MaterialPairs: __il::Il2CppObject {
        fields {
            pub materialIndex: i32,
            pub defaultMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub alternativeMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BTSCharacterMaterialSwitcher+RendererMaterialsPairs")]
cordl_type! {
    #[il2cpp("", "BTSCharacterMaterialSwitcher/RendererMaterialsPairs", feature = "BTSCharacterMaterialSwitcher+RendererMaterialsPairs")]
    class BTSCharacterMaterialSwitcher_RendererMaterialsPairs: __il::Il2CppObject {
        fields {
            pub _renderer: __il::Gc<crate::UnityEngine::Renderer>,
            pub _materialPairs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BTSCharacterMaterialSwitcher_MaterialPairs>>>,
        }
        methods {
            ctor fn New(renderer: __il::Gc<crate::UnityEngine::Renderer>);
            inst fn _ctor(renderer: __il::Gc<crate::UnityEngine::Renderer>) = ".ctor";
            inst fn get_materialPairs() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BTSCharacterMaterialSwitcher_MaterialPairs>>>;
            inst fn get_renderer() -> __il::Gc<crate::UnityEngine::Renderer>;
        }
    }
}
