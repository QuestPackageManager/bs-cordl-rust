use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlPath")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlPath", feature = "UnityEngine+InputSystem+InputControlPath")]
    class InputControlPath: __il::Il2CppObject {
        consts {
            DoubleWildcard: &'static str = "**";
            Separator: __il::Il2CppChar = __il::Il2CppChar('/' as u16);
            SeparatorReplacement: __il::Il2CppChar = __il::Il2CppChar(' ' as u16);
            Wildcard: &'static str = "*";
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputControlPath+HumanReadableStringOptions")]
            pub HumanReadableStringOptions = crate::UnityEngine::InputSystem::InputControlPath_HumanReadableStringOptions;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlPath+ParsedPathComponent")]
            pub ParsedPathComponent = crate::UnityEngine::InputSystem::InputControlPath_ParsedPathComponent;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlPath+PathComponentType")]
            pub PathComponentType = crate::UnityEngine::InputSystem::InputControlPath_PathComponentType;
            #[cfg(feature = "UnityEngine+InputSystem+InputControlPath+PathParser")]
            pub PathParser = crate::UnityEngine::InputSystem::InputControlPath_PathParser;
        }
        methods {
            static fn CleanSlashes(pathComponent: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn Combine(parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ControlLayoutMatchesPathComponent(controlItem: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>, parser: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlPath_PathParser>) -> bool;
            static fn FindControlLayoutRecursive_Il2CppString0(parser: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlPath_PathParser>, layoutName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "FindControlLayoutRecursive";
            static fn FindControlLayoutRecursive_InputControlLayout1(parser: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlPath_PathParser>, layout: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>) -> __il::Gc<__il::Il2CppString> = "FindControlLayoutRecursive";
            static fn MatchByUsageAtDeviceRootRecursive<TControl>(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, path: __il::Gc<__il::Il2CppString>, indexInPath: i32, matches: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlList_1<TControl>>, matchMultiple: bool) -> TControl;
            static fn MatchChildrenRecursive<TControl>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>, indexInPath: i32, matches: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlList_1<TControl>>, matchMultiple: bool) -> TControl;
            static fn MatchControlComponent(expectedControlComponent: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlPath_ParsedPathComponent>, controlItem: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputControlLayout_ControlItem>, matchAlias: bool) -> bool;
            static fn MatchControlsRecursive<TControl>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>, indexInPath: i32, matches: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlList_1<TControl>>, matchMultiple: bool) -> TControl;
            static fn MatchPathComponent(component: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>, indexInPath: __il::ByRefMut<i32>, componentType: crate::UnityEngine::InputSystem::InputControlPath_PathComponentType, startIndexInComponent: i32) -> bool;
            static fn Matches(expected: __il::Gc<__il::Il2CppString>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> bool;
            static fn MatchesPrefix(expected: __il::Gc<__il::Il2CppString>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> bool;
            static fn MatchesRecursive(parser: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlPath_PathParser>, currentControl: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, prefixOnly: bool) -> bool;
            static fn Parse(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputControlPath_ParsedPathComponent>>;
            static fn PathComponentCanYieldMultipleMatches(path: __il::Gc<__il::Il2CppString>, indexInPath: i32) -> bool;
            static fn StringMatches(str: crate::UnityEngine::InputSystem::Utilities::Substring, matchTo: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool;
            static fn ToHumanReadableString_ByRefMut_ByRefMut_InputControlPath_HumanReadableStringOptions_InputControl1(path: __il::Gc<__il::Il2CppString>, deviceLayoutName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, controlPath: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, options: crate::UnityEngine::InputSystem::InputControlPath_HumanReadableStringOptions, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppString> = "ToHumanReadableString";
            static fn ToHumanReadableString_InputControlPath_HumanReadableStringOptions_InputControl0(path: __il::Gc<__il::Il2CppString>, options: crate::UnityEngine::InputSystem::InputControlPath_HumanReadableStringOptions, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppString> = "ToHumanReadableString";
            static fn TryFindChild_InputControl_Il2CppString_i32_0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>, indexInPath: i32) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl> = "TryFindChild";
            static fn TryFindChild_InputControl_Il2CppString_i32_1<TControl>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>, indexInPath: i32) -> TControl = "TryFindChild";
            static fn TryFindControl_InputControl_Il2CppString_i32_0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>, indexInPath: i32) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl> = "TryFindControl";
            static fn TryFindControl_InputControl_Il2CppString_i32_1<TControl>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>, indexInPath: i32) -> TControl = "TryFindControl";
            static fn TryFindControls_ByRefMut_i32_1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>, matches: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>, indexInPath: i32) -> i32 = "TryFindControls";
            static fn TryFindControls_i32_0(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>, indexInPath: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>> = "TryFindControls";
            static fn TryFindControls_i32_ByRefMut2<TControl>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, path: __il::Gc<__il::Il2CppString>, indexInPath: i32, matches: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlList_1<TControl>>) -> i32 = "TryFindControls";
            static fn TryGetControlLayout(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn TryGetDeviceLayout(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn TryGetDeviceUsages(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlPath+HumanReadableStringOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlPath/HumanReadableStringOptions")]
    enum InputControlPath_HumanReadableStringOptions: i32 {
        None = 0i32,
        OmitDevice = 2i32,
        UseShortNames = 4i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlPath+ParsedPathComponent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlPath/ParsedPathComponent", feature = "UnityEngine+InputSystem+InputControlPath+ParsedPathComponent")]
    struct InputControlPath_ParsedPathComponent {
        fields {
            pub m_Layout: crate::UnityEngine::InputSystem::Utilities::Substring,
            pub m_Usages: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::UnityEngine::InputSystem::Utilities::Substring>,
            pub m_Name: crate::UnityEngine::InputSystem::Utilities::Substring,
            pub m_DisplayName: crate::UnityEngine::InputSystem::Utilities::Substring,
        }
        methods {
            static fn ComparePathElementToString(pathElement: crate::UnityEngine::InputSystem::Utilities::Substring, element: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn Matches(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> bool;
            inst fn ToHumanReadableString_Il2CppString_Il2CppString_ByRefMut_ByRefMut_InputControlPath_HumanReadableStringOptions0(parentLayoutName: __il::Gc<__il::Il2CppString>, parentControlPath: __il::Gc<__il::Il2CppString>, referencedLayoutName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, controlPath: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, options: crate::UnityEngine::InputSystem::InputControlPath_HumanReadableStringOptions) -> __il::Gc<__il::Il2CppString> = "ToHumanReadableString";
            static fn ToHumanReadableString_Substring1(substring: crate::UnityEngine::InputSystem::Utilities::Substring) -> __il::Gc<__il::Il2CppString> = "ToHumanReadableString";
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isDoubleWildcard() -> bool;
            inst fn get_isWildcard() -> bool;
            inst fn get_layout() -> __il::Gc<__il::Il2CppString>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_usages() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlPath+PathComponentType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlPath/PathComponentType")]
    enum InputControlPath_PathComponentType: i32 {
        DisplayName = 1i32,
        Layout = 3i32,
        Name = 0i32,
        Usage = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControlPath+PathParser")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControlPath/PathParser", feature = "UnityEngine+InputSystem+InputControlPath+PathParser")]
    struct InputControlPath_PathParser {
        fields {
            pub path: __il::Gc<__il::Il2CppString>,
            pub length: i32,
            pub leftIndexInPath: i32,
            pub rightIndexInPath: i32,
            pub current: crate::UnityEngine::InputSystem::InputControlPath_ParsedPathComponent,
        }
        methods {
            inst fn MoveToNextComponent() -> bool;
            inst fn ParseComponentPart(terminator: __il::Il2CppChar) -> crate::UnityEngine::InputSystem::Utilities::Substring;
            inst fn _ctor(path: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_isAtEnd() -> bool;
        }
    }
}
