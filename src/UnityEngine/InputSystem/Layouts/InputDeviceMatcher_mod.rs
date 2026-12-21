use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputDeviceMatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputDeviceMatcher", feature = "UnityEngine+InputSystem+Layouts+InputDeviceMatcher")]
    struct InputDeviceMatcher {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher>,
        }
        fields {
            pub m_Patterns: __il::Gc<__il::Il2CppArray<crate::System::Collections::Generic::KeyValuePair_2<crate::UnityEngine::InputSystem::Utilities::InternedString, __il::Gc<__il::Il2CppObject>>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputDeviceMatcher+MatcherJson")]
            pub MatcherJson = crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher_MatcherJson;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputDeviceMatcher0(other: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher) -> bool = "Equals";
            static fn FromDeviceDescription(deviceDescription: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetNumPropertiesIn(description: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> i32;
            inst fn MatchPercentage(deviceDescription: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> f32;
            static fn MatchSingleProperty(pattern: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppString>) -> bool;
            static fn MatchSinglePropertyContains(pattern: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn With(key: crate::UnityEngine::InputSystem::Utilities::InternedString, value: __il::Gc<__il::Il2CppObject>, supportRegex: bool) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
            inst fn WithCapability<TValue>(path: __il::Gc<__il::Il2CppString>, value: TValue) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
            inst fn WithDeviceClass(pattern: __il::Gc<__il::Il2CppString>, supportRegex: bool) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
            inst fn WithInterface(pattern: __il::Gc<__il::Il2CppString>, supportRegex: bool) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
            inst fn WithManufacturer(pattern: __il::Gc<__il::Il2CppString>, supportRegex: bool) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
            inst fn WithManufacturerContains(noRegExPattern: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
            inst fn WithProduct(pattern: __il::Gc<__il::Il2CppString>, supportRegex: bool) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
            inst fn WithVersion(pattern: __il::Gc<__il::Il2CppString>, supportRegex: bool) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
            inst fn get_empty() -> bool;
            inst fn get_patterns() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>>;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher, right: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher, right: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputDeviceMatcher+MatcherJson")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputDeviceMatcher/MatcherJson", feature = "UnityEngine+InputSystem+Layouts+InputDeviceMatcher+MatcherJson")]
    struct InputDeviceMatcher_MatcherJson {
        fields {
            pub interface: __il::Gc<__il::Il2CppString>,
            pub interfaces: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub deviceClass: __il::Gc<__il::Il2CppString>,
            pub deviceClasses: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub manufacturer: __il::Gc<__il::Il2CppString>,
            pub manufacturerContains: __il::Gc<__il::Il2CppString>,
            pub manufacturers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub product: __il::Gc<__il::Il2CppString>,
            pub products: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub version: __il::Gc<__il::Il2CppString>,
            pub versions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub capabilities: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher_MatcherJson_Capability>>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Layouts+InputDeviceMatcher+MatcherJson+Capability")]
            pub Capability = crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher_MatcherJson_Capability;
        }
        methods {
            static fn FromMatcher(matcher: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher) -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher_MatcherJson;
            inst fn ToMatcher() -> crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Layouts+InputDeviceMatcher+MatcherJson+Capability"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Layouts", "InputDeviceMatcher/MatcherJson/Capability", feature = "UnityEngine+InputSystem+Layouts+InputDeviceMatcher+MatcherJson+Capability")]
    struct InputDeviceMatcher_MatcherJson_Capability {
        fields {
            pub path: __il::Gc<__il::Il2CppString>,
            pub value: __il::Gc<__il::Il2CppString>,
        }
    }
}
