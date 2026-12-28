use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SpookyHash")]
cordl_type! {
    #[il2cpp("UnityEngine", "SpookyHash", feature = "UnityEngine+SpookyHash")]
    class SpookyHash: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+SpookyHash+U")]
            pub U = crate::UnityEngine::SpookyHash_U;
        }
        methods {
            static fn End(data: __il::Gc<__il::Il2CppObject>, h0: __il::ByRefMut<u64>, h1: __il::ByRefMut<u64>, h2: __il::ByRefMut<u64>, h3: __il::ByRefMut<u64>, h4: __il::ByRefMut<u64>, h5: __il::ByRefMut<u64>, h6: __il::ByRefMut<u64>, h7: __il::ByRefMut<u64>, h8: __il::ByRefMut<u64>, h9: __il::ByRefMut<u64>, h10: __il::ByRefMut<u64>, h11: __il::ByRefMut<u64>);
            static fn EndPartial(h0: __il::ByRefMut<u64>, h1: __il::ByRefMut<u64>, h2: __il::ByRefMut<u64>, h3: __il::ByRefMut<u64>, h4: __il::ByRefMut<u64>, h5: __il::ByRefMut<u64>, h6: __il::ByRefMut<u64>, h7: __il::ByRefMut<u64>, h8: __il::ByRefMut<u64>, h9: __il::ByRefMut<u64>, h10: __il::ByRefMut<u64>, h11: __il::ByRefMut<u64>);
            static fn Hash(message: __il::Gc<__il::Il2CppObject>, length: u64, hash1: __il::Gc<__il::Il2CppObject>, hash2: __il::Gc<__il::Il2CppObject>);
            static fn Mix(data: __il::Gc<__il::Il2CppObject>, s0: __il::ByRefMut<u64>, s1: __il::ByRefMut<u64>, s2: __il::ByRefMut<u64>, s3: __il::ByRefMut<u64>, s4: __il::ByRefMut<u64>, s5: __il::ByRefMut<u64>, s6: __il::ByRefMut<u64>, s7: __il::ByRefMut<u64>, s8: __il::ByRefMut<u64>, s9: __il::ByRefMut<u64>, s10: __il::ByRefMut<u64>, s11: __il::ByRefMut<u64>);
            static fn Rot64(x: __il::ByRefMut<u64>, k: i32);
            static fn Short(message: __il::Gc<__il::Il2CppObject>, length: u64, hash1: __il::Gc<__il::Il2CppObject>, hash2: __il::Gc<__il::Il2CppObject>);
            static fn ShortEnd(h0: __il::ByRefMut<u64>, h1: __il::ByRefMut<u64>, h2: __il::ByRefMut<u64>, h3: __il::ByRefMut<u64>);
            static fn ShortMix(h0: __il::ByRefMut<u64>, h1: __il::ByRefMut<u64>, h2: __il::ByRefMut<u64>, h3: __il::ByRefMut<u64>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+SpookyHash+U")]
cordl_type! {
    #[il2cpp("UnityEngine", "SpookyHash/U", feature = "UnityEngine+SpookyHash+U")]
    struct SpookyHash_U, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            unsafe fn p8, set_p8: __il::Gc<__il::Il2CppObject> = 0x0;
            unsafe fn p32, set_p32: __il::Gc<__il::Il2CppObject> = 0x0;
            unsafe fn p64, set_p64: __il::Gc<__il::Il2CppObject> = 0x0;
            safe fn i, set_i: u64 = 0x0;
        }
        methods {
            inst fn _ctor(p8: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
