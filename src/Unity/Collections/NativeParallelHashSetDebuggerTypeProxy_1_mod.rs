use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeParallelHashSetDebuggerTypeProxy_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeParallelHashSetDebuggerTypeProxy`1", feature = "Unity+Collections+NativeParallelHashSetDebuggerTypeProxy_1")]
    class NativeParallelHashSetDebuggerTypeProxy_1<T>: __il::Il2CppObject {
        fields {
            pub Data: crate::Unity::Collections::NativeParallelHashSet_1<T>,
        }
        methods {
            ctor fn New(data: crate::Unity::Collections::NativeParallelHashSet_1<T>);
            inst fn _ctor(data: crate::Unity::Collections::NativeParallelHashSet_1<T>) = ".ctor";
            inst fn get_Items() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
        }
    }
}
