use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBinding", feature = "UnityEngine+InputSystem+InputBinding")]
    struct InputBinding {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::InputBinding>,
        }
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Id: __il::Gc<__il::Il2CppString>,
            pub m_Path: __il::Gc<__il::Il2CppString>,
            pub m_Interactions: __il::Gc<__il::Il2CppString>,
            pub m_Processors: __il::Gc<__il::Il2CppString>,
            pub m_Groups: __il::Gc<__il::Il2CppString>,
            pub m_Action: __il::Gc<__il::Il2CppString>,
            pub m_Flags: crate::UnityEngine::InputSystem::InputBinding_Flags,
            pub m_OverridePath: __il::Gc<__il::Il2CppString>,
            pub m_OverrideInteractions: __il::Gc<__il::Il2CppString>,
            pub m_OverrideProcessors: __il::Gc<__il::Il2CppString>,
        }
        consts {
            Separator: __il::Il2CppChar = __il::Il2CppChar(';' as u16);
            kSeparatorString: &'static str = ";";
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputBinding+DisplayStringOptions")]
            pub DisplayStringOptions = crate::UnityEngine::InputSystem::InputBinding_DisplayStringOptions;
            #[cfg(feature = "UnityEngine+InputSystem+InputBinding+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::InputBinding_Flags;
            #[cfg(feature = "UnityEngine+InputSystem+InputBinding+MatchOptions")]
            pub MatchOptions = crate::UnityEngine::InputSystem::InputBinding_MatchOptions;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputBinding0(other: crate::UnityEngine::InputSystem::InputBinding) -> bool = "Equals";
            inst fn GenerateId();
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetNameOfComposite() -> __il::Gc<__il::Il2CppString>;
            static fn MaskByGroup(group: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputBinding;
            static fn MaskByGroups(groups: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> crate::UnityEngine::InputSystem::InputBinding;
            inst fn Matches_ByRefMut_InputBinding_MatchOptions1(binding: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBinding>, options: crate::UnityEngine::InputSystem::InputBinding_MatchOptions) -> bool = "Matches";
            inst fn Matches_InputBinding0(binding: crate::UnityEngine::InputSystem::InputBinding) -> bool = "Matches";
            inst fn RemoveOverrides();
            inst fn ToDisplayString_ByRefMut_ByRefMut_InputBinding_DisplayStringOptions_InputControl1(deviceLayoutName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, controlPath: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, options: crate::UnityEngine::InputSystem::InputBinding_DisplayStringOptions, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppString> = "ToDisplayString";
            inst fn ToDisplayString_InputBinding_DisplayStringOptions_InputControl0(options: crate::UnityEngine::InputSystem::InputBinding_DisplayStringOptions, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppString> = "ToDisplayString";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TriggersAction(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> bool;
            inst fn _ctor(path: __il::Gc<__il::Il2CppString>, action: __il::Gc<__il::Il2CppString>, groups: __il::Gc<__il::Il2CppString>, processors: __il::Gc<__il::Il2CppString>, interactions: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_action() -> __il::Gc<__il::Il2CppString>;
            inst fn get_effectiveInteractions() -> __il::Gc<__il::Il2CppString>;
            inst fn get_effectivePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_effectiveProcessors() -> __il::Gc<__il::Il2CppString>;
            inst fn get_groups() -> __il::Gc<__il::Il2CppString>;
            inst fn get_hasOverrides() -> bool;
            inst fn get_id() -> crate::System::Guid;
            inst fn get_interactions() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isComposite() -> bool;
            inst fn get_isEmpty() -> bool;
            inst fn get_isPartOfComposite() -> bool;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_overrideInteractions() -> __il::Gc<__il::Il2CppString>;
            inst fn get_overridePath() -> __il::Gc<__il::Il2CppString>;
            inst fn get_overrideProcessors() -> __il::Gc<__il::Il2CppString>;
            inst fn get_path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_processors() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::InputBinding, right: crate::UnityEngine::InputSystem::InputBinding) -> bool;
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::InputBinding, right: crate::UnityEngine::InputSystem::InputBinding) -> bool;
            inst fn set_action(value: __il::Gc<__il::Il2CppString>);
            inst fn set_groups(value: __il::Gc<__il::Il2CppString>);
            inst fn set_id(value: crate::System::Guid);
            inst fn set_interactions(value: __il::Gc<__il::Il2CppString>);
            inst fn set_isComposite(value: bool);
            inst fn set_isPartOfComposite(value: bool);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_overrideInteractions(value: __il::Gc<__il::Il2CppString>);
            inst fn set_overridePath(value: __il::Gc<__il::Il2CppString>);
            inst fn set_overrideProcessors(value: __il::Gc<__il::Il2CppString>);
            inst fn set_path(value: __il::Gc<__il::Il2CppString>);
            inst fn set_processors(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputBinding+DisplayStringOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBinding/DisplayStringOptions")]
    enum InputBinding_DisplayStringOptions: i32 {
        DontIncludeInteractions = 4i32,
        DontOmitDevice = 2i32,
        DontUseShortDisplayNames = 1i32,
        IgnoreBindingOverrides = 8i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputBinding+Flags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBinding/Flags")]
    enum InputBinding_Flags: i32 {
        Composite = 4i32,
        None = 0i32,
        PartOfComposite = 8i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputBinding+MatchOptions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputBinding/MatchOptions")]
    enum InputBinding_MatchOptions: i32 {
        EmptyGroupMatchesAny = 1i32,
    }
}
