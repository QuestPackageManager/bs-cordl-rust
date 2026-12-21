use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalDeclaration")]
cordl_type! {
    #[il2cpp("Zenject", "SignalDeclaration", feature = "Zenject+SignalDeclaration")]
    class SignalDeclaration: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::ITickable,
        }
        fields {
            pub _subscriptions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::SignalSubscription>>>,
            pub _asyncQueue: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>,
            pub _bindingId: crate::Zenject::BindingId,
            pub _missingHandlerResponses: crate::Zenject::SignalMissingHandlerResponses,
            pub _isAsync: bool,
            pub _settings: __il::Gc<crate::Zenject::ZenjectSettings_SignalSettings>,
            pub _TickPriority_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "Zenject+SignalDeclaration+Factory")]
            pub Factory = crate::Zenject::SignalDeclaration_Factory;
        }
        methods {
            inst fn Add(subscription: __il::Gc<crate::Zenject::SignalSubscription>);
            inst fn Dispose();
            inst fn Fire(signal: __il::Gc<__il::Il2CppObject>);
            inst fn FireInternal(subscriptions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::SignalSubscription>>>, signal: __il::Gc<__il::Il2CppObject>);
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>, zenjectSettings: __il::Gc<crate::Zenject::ZenjectSettings>);
            inst fn Remove(subscription: __il::Gc<crate::Zenject::SignalSubscription>);
            inst fn Tick();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>, zenjectSettings: __il::Gc<crate::Zenject::ZenjectSettings>) = ".ctor";
            inst fn get_BindingId() -> crate::Zenject::BindingId;
            inst fn get_IsAsync() -> bool;
            inst fn get_TickPriority() -> i32;
            inst fn set_TickPriority(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+SignalDeclaration+Factory")]
cordl_type! {
    #[il2cpp("Zenject", "SignalDeclaration/Factory", feature = "Zenject+SignalDeclaration+Factory")]
    class SignalDeclaration_Factory: crate::Zenject::PlaceholderFactory_2<__il::Gc<crate::Zenject::SignalDeclarationBindInfo>, __il::Gc<crate::Zenject::SignalDeclaration>> {
        methods {
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
