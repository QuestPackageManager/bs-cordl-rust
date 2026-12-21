use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+DebugData")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger", "DebugData", feature = "Meta+XR+ImmersiveDebugger+DebugData")]
    class DebugData: __il::Il2CppObject {
        fields {
            pub AssemblyName: __il::Gc<__il::Il2CppString>,
            pub DebugTypes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(assemblyName: __il::Gc<__il::Il2CppString>, types: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(assemblyName: __il::Gc<__il::Il2CppString>, types: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
