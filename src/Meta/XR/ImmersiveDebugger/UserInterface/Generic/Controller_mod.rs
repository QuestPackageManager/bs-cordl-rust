use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Controller")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Controller", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Controller")]
    class Controller: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _visibility: bool,
            pub _refreshLayoutRequested: bool,
            pub _hasRectTransform: bool,
            pub _layoutStyleHasChanged: bool,
            pub _layoutStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle>,
            pub _children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>>>,
            pub _Owner_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>,
            pub _Transform_k__BackingField: __il::Gc<crate::UnityEngine::Transform>,
            pub _RectTransform_k__BackingField: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _GameObject_k__BackingField: __il::Gc<crate::UnityEngine::GameObject>,
            pub _mask: __il::Gc<crate::UnityEngine::UI::RectMask2D>,
            pub OnVisibilityChangedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>>>,
            pub _transparent: bool,
        }
        methods {
            inst fn Append_Controller1(controller: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>) = "Append";
            inst fn Append_Il2CppString0<T>(childName: __il::Gc<__il::Il2CppString>) -> T = "Append";
            inst fn Clear(destroy: bool);
            static fn GetVec2FromLayout(anchor: crate::UnityEngine::TextAnchor) -> crate::UnityEngine::Vector2;
            inst fn Hide();
            inst fn InsertAfter<T>(childName: __il::Gc<__il::Il2CppString>, previous: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>) -> T;
            inst fn InsertBefore<T>(childName: __il::Gc<__il::Il2CppString>, next: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>) -> T;
            ctor fn New();
            inst fn OnDestroy();
            virtual(4) fn OnTransparencyChanged();
            inst fn OnVisibilityChanged();
            inst fn Prepend<T>(childName: __il::Gc<__il::Il2CppString>) -> T;
            inst fn RefreshLayout();
            virtual(7) fn RefreshLayoutPostChildren();
            virtual(6) fn RefreshLayoutPreChildren();
            inst fn Remove(controller: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>, destroy: bool);
            inst fn SetHeight(height: f32);
            inst fn SetWidth(width: f32);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn SetupChildController<T>(childName: __il::Gc<__il::Il2CppString>) -> T;
            inst fn Show();
            inst fn ToggleVisibility();
            inst fn UpdateRefreshLayout(force: bool);
            inst fn _ctor() = ".ctor";
            inst fn add_OnVisibilityChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>>>);
            inst fn get_Children() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>>>;
            inst fn get_GameObject() -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn get_LayoutStyle() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle>;
            inst fn get_Owner() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>;
            inst fn get_RectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_Transform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_Transparent() -> bool;
            inst fn get_Visibility() -> bool;
            inst fn remove_OnVisibilityChangedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>>>);
            inst fn set_GameObject(value: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn set_LayoutStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle>);
            inst fn set_Owner(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn set_RectTransform(value: __il::Gc<crate::UnityEngine::RectTransform>);
            inst fn set_Transform(value: __il::Gc<crate::UnityEngine::Transform>);
            inst fn set_Transparent(value: bool);
            inst fn set_Visibility(value: bool);
        }
    }
}
