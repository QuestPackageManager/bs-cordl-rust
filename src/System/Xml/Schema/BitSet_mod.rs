use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+BitSet")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "BitSet", feature = "System+Xml+Schema+BitSet")]
    class BitSet: __il::Il2CppObject {
        fields {
            pub count: i32,
            pub bits: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            inst fn And(other: __il::Gc<crate::System::Xml::Schema::BitSet>);
            inst fn Clear();
            inst fn Clone() -> __il::Gc<crate::System::Xml::Schema::BitSet>;
            inst fn EnsureLength(nRequiredLength: i32);
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn Get(index: i32) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn Intersects(other: __il::Gc<crate::System::Xml::Schema::BitSet>) -> bool;
            ctor fn New_0();
            ctor fn New_i32_1(count: i32);
            inst fn NextSet(startFrom: i32) -> i32;
            inst fn Or(other: __il::Gc<crate::System::Xml::Schema::BitSet>);
            inst fn Set(index: i32);
            inst fn Subscript(bitIndex: i32) -> i32;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(count: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> bool;
        }
    }
}
