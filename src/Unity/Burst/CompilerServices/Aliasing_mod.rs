use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+CompilerServices+Aliasing")]
cordl_type! {
    #[il2cpp("Unity.Burst.CompilerServices", "Aliasing", feature = "Unity+Burst+CompilerServices+Aliasing")]
    class Aliasing: __il::Il2CppObject {
        methods {
            static fn ExpectAliased_ByRef_ByRef1<A, B>(a: __il::ByRef<A>, b: __il::ByRef<B>) = "ExpectAliased";
            static fn ExpectAliased_ByRef_Il2CppObject3<A>(a: __il::ByRef<A>, b: __il::Gc<__il::Il2CppObject>) = "ExpectAliased";
            static fn ExpectAliased_Il2CppObject_ByRef2<B>(a: __il::Gc<__il::Il2CppObject>, b: __il::ByRef<B>) = "ExpectAliased";
            static fn ExpectAliased_Il2CppObject_Il2CppObject0(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) = "ExpectAliased";
            static fn ExpectNotAliased_ByRef_ByRef1<A, B>(a: __il::ByRef<A>, b: __il::ByRef<B>) = "ExpectNotAliased";
            static fn ExpectNotAliased_ByRef_Il2CppObject3<A>(a: __il::ByRef<A>, b: __il::Gc<__il::Il2CppObject>) = "ExpectNotAliased";
            static fn ExpectNotAliased_Il2CppObject_ByRef2<B>(a: __il::Gc<__il::Il2CppObject>, b: __il::ByRef<B>) = "ExpectNotAliased";
            static fn ExpectNotAliased_Il2CppObject_Il2CppObject0(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) = "ExpectNotAliased";
        }
    }
}
