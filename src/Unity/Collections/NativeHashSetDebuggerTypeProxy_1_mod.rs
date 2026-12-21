use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeHashSetDebuggerTypeProxy_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeHashSetDebuggerTypeProxy`1", feature = "Unity+Collections+NativeHashSetDebuggerTypeProxy_1")]
    class NativeHashSetDebuggerTypeProxy_1<T>: __il::Il2CppObject {
        fields {
            pub Data: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(data: crate::Unity::Collections::NativeHashSet_1<T>);
            inst fn _ctor(data: crate::Unity::Collections::NativeHashSet_1<T>) = ".ctor";
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
        }
    }
}
