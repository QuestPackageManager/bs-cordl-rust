use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Manager+WatchManager")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Manager", "WatchManager", feature = "Meta+XR+ImmersiveDebugger+Manager+WatchManager")]
    class WatchManager: __il::Il2CppObject {
        implements {
            crate::Meta::XR::ImmersiveDebugger::Manager::IDebugManager,
        }
        fields {
            pub WatchesDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<crate::System::Reflection::MemberInfo>, __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>>>>>>,
            pub _uiPanel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel>,
            pub _instanceCache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>,
        }
        methods {
            inst fn GetCountPerType(_cordl_type: __il::Gc<crate::System::Type>) -> i32;
            static fn IsMemberValidForWatch(member: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool;
            ctor fn New();
            inst fn ProcessType(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn ProcessTypeFromHierarchy(item: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Hierarchy::Item>, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn ProcessTypeFromInspector(_cordl_type: __il::Gc<crate::System::Type>, handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, memberAttribute: __il::Gc<crate::Meta::XR::ImmersiveDebugger::DebugMember>);
            inst fn Setup(panel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IDebugUIPanel>, cache: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceCache>);
            inst fn _ctor() = ".ctor";
            inst fn get_TelemetryAnnotation() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
