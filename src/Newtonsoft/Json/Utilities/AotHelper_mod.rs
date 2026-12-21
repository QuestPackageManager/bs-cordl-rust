use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+AotHelper")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "AotHelper", feature = "Newtonsoft+Json+Utilities+AotHelper")]
    class AotHelper: __il::Il2CppObject {
        methods {
            static fn Ensure(action: __il::Gc<crate::System::Action>);
            static fn EnsureDictionary<TKey, TValue>();
            static fn EnsureList<T>();
            static fn EnsureType<T>();
            static fn IsFalse() -> bool;
        }
    }
}
