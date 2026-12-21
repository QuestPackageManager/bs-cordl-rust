use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+InspectedDataRegistry")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "InspectedDataRegistry", feature = "Meta+XR+ImmersiveDebugger+InspectedDataRegistry")]
    class InspectedDataRegistry: __il::Il2CppObject {
        methods {
            static fn Add(_cordl_type: __il::Gc<crate::System::Type>, inspectedMember: __il::Gc<crate::Meta::XR::ImmersiveDebugger::InspectedMember>);
            static fn GetMembersForType<T>(_cordl_type: __il::Gc<crate::System::Type>, filterCallback: __il::Gc<crate::System::Func_3<T, __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>, bool>>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<T, __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>>>>;
            static fn Reset();
        }
    }
}
