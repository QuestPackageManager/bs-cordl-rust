use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalSubscriptionId")]
cordl_type! {
    #[il2cpp("Zenject", "SignalSubscriptionId", feature = "Zenject+SignalSubscriptionId")]
    struct SignalSubscriptionId {
        implements {
            crate::System::IEquatable_1<crate::Zenject::SignalSubscriptionId>,
        }
        fields {
            pub _signalId: crate::Zenject::BindingId,
            pub _callback: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(that: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SignalSubscriptionId1(that: crate::Zenject::SignalSubscriptionId) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(signalId: crate::Zenject::BindingId, callback: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Callback() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_SignalId() -> crate::Zenject::BindingId;
            static fn op_Equality(left: crate::Zenject::SignalSubscriptionId, right: crate::Zenject::SignalSubscriptionId) -> bool;
            static fn op_Inequality(left: crate::Zenject::SignalSubscriptionId, right: crate::Zenject::SignalSubscriptionId) -> bool;
        }
    }
}
