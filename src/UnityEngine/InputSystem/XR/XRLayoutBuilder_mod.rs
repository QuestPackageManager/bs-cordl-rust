use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+XRLayoutBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "XRLayoutBuilder", feature = "UnityEngine+InputSystem+XR+XRLayoutBuilder")]
    class XRLayoutBuilder: __il::Il2CppObject {
        fields {
            pub parentLayout: __il::Gc<__il::Il2CppString>,
            pub interfaceName: __il::Gc<__il::Il2CppString>,
            pub descriptor: __il::Gc<crate::UnityEngine::InputSystem::XR::XRDeviceDescriptor>,
        }
        methods {
            inst fn Build() -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>;
            static fn ConvertPotentialAliasToName(layout: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>, nameOrAlias: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetParentControlName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetSizeOfFeature(featureDescriptor: crate::UnityEngine::InputSystem::XR::XRFeatureDescriptor) -> u32;
            inst fn IsPoseControl(features: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::XR::XRFeatureDescriptor>>, startIndex: i32) -> bool;
            inst fn IsSubControl(name: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New();
            static fn OnFindLayoutForDevice(description: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>, matchedLayout: __il::Gc<__il::Il2CppString>, executeCommandDelegate: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceExecuteCommandDelegate>) -> __il::Gc<__il::Il2CppString>;
            static fn SanitizeString(original: __il::Gc<__il::Il2CppString>, allowPaths: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
