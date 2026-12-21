use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Utils+InstanceCache")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Utils", "InstanceCache", feature = "Meta+XR+ImmersiveDebugger+Utils+InstanceCache")]
    class InstanceCache: __il::Il2CppObject {
        fields {
            pub CacheData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle>>>>,
            pub _emptyCache: __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle>>,
            pub OnCacheChangedForTypeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Type>>>,
            pub OnInstanceAdded: __il::Gc<crate::System::Func_2<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IInspector>>>,
            pub OnInstanceRemoved: __il::Gc<crate::System::Action_1<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle>>,
        }
        methods {
            inst fn FetchObjectsHandlesOfType(classType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle>>;
            inst fn GetCacheDataForClass(classType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle>>;
            ctor fn New();
            inst fn RegisterClassType(classType: __il::Gc<crate::System::Type>);
            inst fn RegisterClassTypes(types: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>);
            inst fn RegisterHandle(handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle);
            inst fn RetrieveInstances();
            inst fn UnregisterHandle(handle: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle);
            inst fn _ctor() = ".ctor";
            inst fn add_OnCacheChangedForTypeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Type>>>);
            inst fn add_OnInstanceAdded(value: __il::Gc<crate::System::Func_2<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IInspector>>>);
            inst fn add_OnInstanceRemoved(value: __il::Gc<crate::System::Action_1<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle>>);
            inst fn remove_OnCacheChangedForTypeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Type>>>);
            inst fn remove_OnInstanceAdded(value: __il::Gc<crate::System::Func_2<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle, __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::IInspector>>>);
            inst fn remove_OnInstanceRemoved(value: __il::Gc<crate::System::Action_1<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle>>);
        }
    }
}
