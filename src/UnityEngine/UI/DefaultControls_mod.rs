use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+DefaultControls")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "DefaultControls", feature = "UnityEngine+UI+DefaultControls")]
    class DefaultControls: __il::Il2CppObject {
        consts {
            kThickHeight: f32 = 30f32;
            kThinHeight: f32 = 20f32;
            kWidth: f32 = 160f32;
        }
        types {
            #[cfg(feature = "UnityEngine+UI+DefaultControls+DefaultRuntimeFactory")]
            pub DefaultRuntimeFactory = crate::UnityEngine::UI::DefaultControls_DefaultRuntimeFactory;
            #[cfg(feature = "UnityEngine+UI+DefaultControls+IFactoryControls")]
            IFactoryControls = crate::UnityEngine::UI::DefaultControls_IFactoryControls;
            #[cfg(feature = "UnityEngine+UI+DefaultControls+Resources")]
            pub Resources = crate::UnityEngine::UI::DefaultControls_Resources;
        }
        methods {
            static fn CreateButton(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateDropdown(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateImage(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateInputField(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreatePanel(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateRawImage(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateScrollView(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateScrollbar(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateSlider(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateText(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateToggle(resources: crate::UnityEngine::UI::DefaultControls_Resources) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateUIElementRoot(name: __il::Gc<__il::Il2CppString>, _cordl_size: crate::UnityEngine::Vector2, components: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn CreateUIObject(name: __il::Gc<__il::Il2CppString>, parent: __il::Gc<crate::UnityEngine::GameObject>, components: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::UnityEngine::GameObject>;
            static fn SetDefaultColorTransitionValues(slider: __il::Gc<crate::UnityEngine::UI::Selectable>);
            static fn SetDefaultTextValues(lbl: __il::Gc<crate::UnityEngine::UI::Text>);
            static fn SetLayerRecursively(go: __il::Gc<crate::UnityEngine::GameObject>, layer: i32);
            static fn SetParentAndAlign(child: __il::Gc<crate::UnityEngine::GameObject>, parent: __il::Gc<crate::UnityEngine::GameObject>);
            static fn get_factory() -> __il::Gc<crate::UnityEngine::UI::DefaultControls_IFactoryControls>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+DefaultControls+DefaultRuntimeFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "DefaultControls/DefaultRuntimeFactory", feature = "UnityEngine+UI+DefaultControls+DefaultRuntimeFactory")]
    class DefaultControls_DefaultRuntimeFactory: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UI::DefaultControls_IFactoryControls,
        }
        methods {
            inst fn CreateGameObject(name: __il::Gc<__il::Il2CppString>, components: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::UnityEngine::GameObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+DefaultControls+IFactoryControls")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "DefaultControls/IFactoryControls", feature = "UnityEngine+UI+DefaultControls+IFactoryControls")]
    interface DefaultControls_IFactoryControls, contract = DefaultControls_IFactoryControls_Methods {
        methods {
            virtual(0) fn CreateGameObject(name: __il::Gc<__il::Il2CppString>, components: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::UnityEngine::GameObject>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+DefaultControls+Resources")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "DefaultControls/Resources", feature = "UnityEngine+UI+DefaultControls+Resources")]
    struct DefaultControls_Resources {
        fields {
            pub standard: __il::Gc<crate::UnityEngine::Sprite>,
            pub background: __il::Gc<crate::UnityEngine::Sprite>,
            pub inputField: __il::Gc<crate::UnityEngine::Sprite>,
            pub knob: __il::Gc<crate::UnityEngine::Sprite>,
            pub checkmark: __il::Gc<crate::UnityEngine::Sprite>,
            pub dropdown: __il::Gc<crate::UnityEngine::Sprite>,
            pub mask: __il::Gc<crate::UnityEngine::Sprite>,
        }
    }
}
