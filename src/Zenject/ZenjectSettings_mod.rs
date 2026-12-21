use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ZenjectSettings")]
cordl_type! {
    #[il2cpp("Zenject", "ZenjectSettings", feature = "Zenject+ZenjectSettings")]
    class ZenjectSettings: __il::Il2CppObject {
        fields {
            pub _ensureDeterministicDestructionOrderOnApplicationQuit: bool,
            pub _displayWarningWhenResolvingDuringInstall: bool,
            pub _validationRootResolveMethod: crate::Zenject::RootResolveMethods,
            pub _validationErrorResponse: crate::Zenject::ValidationErrorResponses,
            pub _signalSettings: __il::Gc<crate::Zenject::ZenjectSettings_SignalSettings>,
        }
        types {
            #[cfg(feature = "Zenject+ZenjectSettings+SignalSettings")]
            pub SignalSettings = crate::Zenject::ZenjectSettings_SignalSettings;
        }
        methods {
            ctor fn New_1();
            ctor fn New_ValidationErrorResponses_RootResolveMethods__cordl_bool__cordl_bool_ZenjectSettings_SignalSettings0(validationErrorResponse: crate::Zenject::ValidationErrorResponses, validationRootResolveMethod: crate::Zenject::RootResolveMethods, displayWarningWhenResolvingDuringInstall: bool, ensureDeterministicDestructionOrderOnApplicationQuit: bool, signalSettings: __il::Gc<crate::Zenject::ZenjectSettings_SignalSettings>);
            static fn NoDomainReloadInit();
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_ValidationErrorResponses_RootResolveMethods__cordl_bool__cordl_bool_ZenjectSettings_SignalSettings0(validationErrorResponse: crate::Zenject::ValidationErrorResponses, validationRootResolveMethod: crate::Zenject::RootResolveMethods, displayWarningWhenResolvingDuringInstall: bool, ensureDeterministicDestructionOrderOnApplicationQuit: bool, signalSettings: __il::Gc<crate::Zenject::ZenjectSettings_SignalSettings>) = ".ctor";
            inst fn get_DisplayWarningWhenResolvingDuringInstall() -> bool;
            inst fn get_EnsureDeterministicDestructionOrderOnApplicationQuit() -> bool;
            inst fn get_Signals() -> __il::Gc<crate::Zenject::ZenjectSettings_SignalSettings>;
            inst fn get_ValidationErrorResponse() -> crate::Zenject::ValidationErrorResponses;
            inst fn get_ValidationRootResolveMethod() -> crate::Zenject::RootResolveMethods;
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+ZenjectSettings+SignalSettings")]
cordl_type! {
    #[il2cpp("Zenject", "ZenjectSettings/SignalSettings", feature = "Zenject+ZenjectSettings+SignalSettings")]
    class ZenjectSettings_SignalSettings: __il::Il2CppObject {
        fields {
            pub _defaultSyncMode: crate::Zenject::SignalDefaultSyncModes,
            pub _missingHandlerDefaultResponse: crate::Zenject::SignalMissingHandlerResponses,
            pub _requireStrictUnsubscribe: bool,
            pub _defaultAsyncTickPriority: i32,
        }
        methods {
            ctor fn New_1();
            ctor fn New_SignalDefaultSyncModes_SignalMissingHandlerResponses__cordl_bool_i32_0(defaultSyncMode: crate::Zenject::SignalDefaultSyncModes, missingHandlerDefaultResponse: crate::Zenject::SignalMissingHandlerResponses, requireStrictUnsubscribe: bool, defaultAsyncTickPriority: i32);
            static fn SignalSettingsNoDomainReloadInit();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_SignalDefaultSyncModes_SignalMissingHandlerResponses__cordl_bool_i32_0(defaultSyncMode: crate::Zenject::SignalDefaultSyncModes, missingHandlerDefaultResponse: crate::Zenject::SignalMissingHandlerResponses, requireStrictUnsubscribe: bool, defaultAsyncTickPriority: i32) = ".ctor";
            inst fn get_DefaultAsyncTickPriority() -> i32;
            inst fn get_DefaultSyncMode() -> crate::Zenject::SignalDefaultSyncModes;
            inst fn get_MissingHandlerDefaultResponse() -> crate::Zenject::SignalMissingHandlerResponses;
            inst fn get_RequireStrictUnsubscribe() -> bool;
        }
    }
}
