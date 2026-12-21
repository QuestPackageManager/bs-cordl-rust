use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+FastResourceComparer")]
cordl_type! {
    #[il2cpp("System.Resources", "FastResourceComparer", feature = "System+Resources+FastResourceComparer")]
    class FastResourceComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<__il::Il2CppString>>,
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<__il::Il2CppString>>,
            crate::System::Collections::IComparer,
            crate::System::Collections::IEqualityComparer,
        }
        methods {
            static fn CompareOrdinal_Il2CppArray_i32_Il2CppString1(bytes: __il::Gc<__il::Il2CppArray<u8>>, aCharLength: i32, b: __il::Gc<__il::Il2CppString>) -> i32 = "CompareOrdinal";
            static fn CompareOrdinal_Il2CppObject_i32_Il2CppString2(a: __il::Gc<__il::Il2CppObject>, byteLen: i32, b: __il::Gc<__il::Il2CppString>) -> i32 = "CompareOrdinal";
            static fn CompareOrdinal_Il2CppString_Il2CppArray_i32_0(a: __il::Gc<__il::Il2CppString>, bytes: __il::Gc<__il::Il2CppArray<u8>>, bCharLength: i32) -> i32 = "CompareOrdinal";
            inst fn Compare_Il2CppObject_Il2CppObject0(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) -> i32 = "Compare";
            inst fn Compare_Il2CppString_Il2CppString1(a: __il::Gc<__il::Il2CppString>, b: __il::Gc<__il::Il2CppString>) -> i32 = "Compare";
            inst fn Equals_Il2CppObject_Il2CppObject1(a: __il::Gc<__il::Il2CppObject>, b: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Il2CppString_Il2CppString0(a: __il::Gc<__il::Il2CppString>, b: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            inst fn GetHashCode_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>) -> i32 = "GetHashCode";
            inst fn GetHashCode_Il2CppString1(key: __il::Gc<__il::Il2CppString>) -> i32 = "GetHashCode";
            static fn HashFunction(key: __il::Gc<__il::Il2CppString>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
