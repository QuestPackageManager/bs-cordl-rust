use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalBus")]
cordl_type! {
    #[il2cpp("Zenject", "SignalBus", feature = "Zenject+SignalBus")]
    class SignalBus: __il::Il2CppObject {
        implements {
            crate::Zenject::ILateDisposable,
        }
        fields {
            pub _subscriptionPool: __il::Gc<crate::Zenject::SignalSubscription_Pool>,
            pub _localDeclarationMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Zenject::BindingId, __il::Gc<crate::Zenject::SignalDeclaration>>>,
            pub _parentBus: __il::Gc<crate::Zenject::SignalBus>,
            pub _subscriptionMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::Zenject::SignalSubscriptionId, __il::Gc<crate::Zenject::SignalSubscription>>>,
            pub _settings: __il::Gc<crate::Zenject::ZenjectSettings_SignalSettings>,
            pub _signalDeclarationFactory: __il::Gc<crate::Zenject::SignalDeclaration_Factory>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
        }
        methods {
            inst fn DeclareSignal_Il2CppObject_Nullable_1_0<T>(identifier: __il::Gc<__il::Il2CppObject>, missingHandlerResponse: crate::System::Nullable_1<crate::Zenject::SignalMissingHandlerResponses>, forceAsync: crate::System::Nullable_1<bool>, asyncTickPriority: crate::System::Nullable_1<i32>) = "DeclareSignal";
            inst fn DeclareSignal_Type_Il2CppObject_Nullable_1_1(signalType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, missingHandlerResponse: crate::System::Nullable_1<crate::Zenject::SignalMissingHandlerResponses>, forceAsync: crate::System::Nullable_1<bool>, asyncTickPriority: crate::System::Nullable_1<i32>) = "DeclareSignal";
            inst fn FireId_Il2CppObject1<TSignal>(identifier: __il::Gc<__il::Il2CppObject>) = "FireId";
            inst fn FireId_Il2CppObject2(identifier: __il::Gc<__il::Il2CppObject>, signal: __il::Gc<__il::Il2CppObject>) = "FireId";
            inst fn FireId_TSignal0<TSignal>(identifier: __il::Gc<__il::Il2CppObject>, signal: TSignal) = "FireId";
            inst fn Fire_1<TSignal>() = "Fire";
            inst fn Fire_Il2CppObject2(signal: __il::Gc<__il::Il2CppObject>) = "Fire";
            inst fn Fire_TSignal0<TSignal>(signal: TSignal) = "Fire";
            inst fn GetDeclaration_BindingId__cordl_bool1(signalId: crate::Zenject::BindingId, requireDeclaration: bool) -> __il::Gc<crate::Zenject::SignalDeclaration> = "GetDeclaration";
            inst fn GetDeclaration_Type_Il2CppObject__cordl_bool0(signalType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, requireDeclaration: bool) -> __il::Gc<crate::Zenject::SignalDeclaration> = "GetDeclaration";
            inst fn LateDispose();
            ctor fn New(signalDeclarations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::SignalDeclaration>>>, parentBus: __il::Gc<crate::Zenject::SignalBus>, zenjectSettings: __il::Gc<crate::Zenject::ZenjectSettings>, subscriptionPool: __il::Gc<crate::Zenject::SignalSubscription_Pool>, signalDeclarationFactory: __il::Gc<crate::Zenject::SignalDeclaration_Factory>, container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn SubscribeId_Il2CppObject_Action0<TSignal>(identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action>) = "SubscribeId";
            inst fn SubscribeId_Il2CppObject_Action_1_1<TSignal>(identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<TSignal>>) = "SubscribeId";
            inst fn SubscribeId_Type_Il2CppObject_Action_1_2(signalType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = "SubscribeId";
            inst fn SubscribeInternal_BindingId_Il2CppObject_Action_1_1(signalId: crate::Zenject::BindingId, token: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = "SubscribeInternal";
            inst fn SubscribeInternal_SignalSubscriptionId_Action_1_2(id: crate::Zenject::SignalSubscriptionId, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = "SubscribeInternal";
            inst fn SubscribeInternal_Type_Il2CppObject_Il2CppObject_Action_1_0(signalType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, token: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = "SubscribeInternal";
            inst fn Subscribe_Action0<TSignal>(callback: __il::Gc<crate::System::Action>) = "Subscribe";
            inst fn Subscribe_Action_1_1<TSignal>(callback: __il::Gc<crate::System::Action_1<TSignal>>) = "Subscribe";
            inst fn Subscribe_Type_Action_1_2(signalType: __il::Gc<crate::System::Type>, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = "Subscribe";
            inst fn TryFireId_Il2CppObject1<TSignal>(identifier: __il::Gc<__il::Il2CppObject>) = "TryFireId";
            inst fn TryFireId_Il2CppObject2(identifier: __il::Gc<__il::Il2CppObject>, signal: __il::Gc<__il::Il2CppObject>) = "TryFireId";
            inst fn TryFireId_TSignal0<TSignal>(identifier: __il::Gc<__il::Il2CppObject>, signal: TSignal) = "TryFireId";
            inst fn TryFire_1<TSignal>() = "TryFire";
            inst fn TryFire_Il2CppObject2(signal: __il::Gc<__il::Il2CppObject>) = "TryFire";
            inst fn TryFire_TSignal0<TSignal>(signal: TSignal) = "TryFire";
            inst fn TryUnsubscribeId_Il2CppObject_Action0<TSignal>(identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action>) = "TryUnsubscribeId";
            inst fn TryUnsubscribeId_Il2CppObject_Action_1_3<TSignal>(identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<TSignal>>) = "TryUnsubscribeId";
            inst fn TryUnsubscribeId_Type_Il2CppObject_Action1(signalType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action>) = "TryUnsubscribeId";
            inst fn TryUnsubscribeId_Type_Il2CppObject_Action_1_2(signalType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = "TryUnsubscribeId";
            inst fn TryUnsubscribe_Action0<TSignal>(callback: __il::Gc<crate::System::Action>) = "TryUnsubscribe";
            inst fn TryUnsubscribe_Action_1_3<TSignal>(callback: __il::Gc<crate::System::Action_1<TSignal>>) = "TryUnsubscribe";
            inst fn TryUnsubscribe_Type_Action1(signalType: __il::Gc<crate::System::Type>, callback: __il::Gc<crate::System::Action>) = "TryUnsubscribe";
            inst fn TryUnsubscribe_Type_Action_1_2(signalType: __il::Gc<crate::System::Type>, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = "TryUnsubscribe";
            inst fn UnsubscribeId_Il2CppObject_Action0<TSignal>(identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action>) = "UnsubscribeId";
            inst fn UnsubscribeId_Il2CppObject_Action_1_3<TSignal>(identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<TSignal>>) = "UnsubscribeId";
            inst fn UnsubscribeId_Type_Il2CppObject_Action1(signalType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action>) = "UnsubscribeId";
            inst fn UnsubscribeId_Type_Il2CppObject_Action_1_2(signalType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = "UnsubscribeId";
            inst fn UnsubscribeInternal_BindingId_Il2CppObject__cordl_bool1(signalId: crate::Zenject::BindingId, token: __il::Gc<__il::Il2CppObject>, throwIfMissing: bool) = "UnsubscribeInternal";
            inst fn UnsubscribeInternal_SignalSubscriptionId__cordl_bool2(id: crate::Zenject::SignalSubscriptionId, throwIfMissing: bool) = "UnsubscribeInternal";
            inst fn UnsubscribeInternal_Type_Il2CppObject_Il2CppObject__cordl_bool0(signalType: __il::Gc<crate::System::Type>, identifier: __il::Gc<__il::Il2CppObject>, token: __il::Gc<__il::Il2CppObject>, throwIfMissing: bool) = "UnsubscribeInternal";
            inst fn Unsubscribe_Action0<TSignal>(callback: __il::Gc<crate::System::Action>) = "Unsubscribe";
            inst fn Unsubscribe_Action_1_3<TSignal>(callback: __il::Gc<crate::System::Action_1<TSignal>>) = "Unsubscribe";
            inst fn Unsubscribe_Type_Action1(signalType: __il::Gc<crate::System::Type>, callback: __il::Gc<crate::System::Action>) = "Unsubscribe";
            inst fn Unsubscribe_Type_Action_1_2(signalType: __il::Gc<crate::System::Type>, callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>) = "Unsubscribe";
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(signalDeclarations: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::SignalDeclaration>>>, parentBus: __il::Gc<crate::Zenject::SignalBus>, zenjectSettings: __il::Gc<crate::Zenject::ZenjectSettings>, subscriptionPool: __il::Gc<crate::Zenject::SignalSubscription_Pool>, signalDeclarationFactory: __il::Gc<crate::Zenject::SignalDeclaration_Factory>, container: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
            inst fn get_NumSubscribers() -> i32;
            inst fn get_ParentBus() -> __il::Gc<crate::Zenject::SignalBus>;
        }
    }
}
