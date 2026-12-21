use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Utils+AssemblyParser")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Utils", "AssemblyParser", feature = "Meta+XR+ImmersiveDebugger+Utils+AssemblyParser")]
    class AssemblyParser: __il::Il2CppObject {
        methods {
            static fn GetAllAssemblies() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::Assembly>>>;
            static fn GetImmersiveDebuggerEnabled() -> bool;
            static fn Init();
            static fn LoadAssembliesAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn LoadAssembliesMainThread(ignorePrebakedAsset: bool) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn OnLoad();
            static fn Refresh(ignorePrebakedAsset: bool);
            static fn RefreshWhenPlaying();
            static fn RegisterAssemblyTypes(del: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>>>);
            static fn Unregister(del: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>>>);
            static fn add_OnAssemblyParsed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>>>);
            static fn get_Enabled() -> bool;
            static fn get_Ready() -> bool;
            static fn remove_OnAssemblyParsed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Type>>>>>);
        }
    }
}
