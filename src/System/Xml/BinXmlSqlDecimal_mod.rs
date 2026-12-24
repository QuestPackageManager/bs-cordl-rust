use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+BinXmlSqlDecimal")]
cordl_type! {
    #[il2cpp("System.Xml", "BinXmlSqlDecimal", feature = "System+Xml+BinXmlSqlDecimal")]
    struct BinXmlSqlDecimal {
        fields {
            pub m_bLen: u8,
            pub m_bPrec: u8,
            pub m_bScale: u8,
            pub m_bSign: u8,
            pub m_data1: u32,
            pub m_data2: u32,
            pub m_data3: u32,
            pub m_data4: u32,
        }
        methods {
            static fn ChFromDigit(uiDigit: u32) -> __il::Il2CppChar;
            static fn MpDiv1(rgulU: __il::Gc<__il::Il2CppArray<u32>>, ciulU: __il::ByRefMut<i32>, iulD: u32, iulR: __il::ByRefMut<u32>);
            static fn MpNormalize(rgulU: __il::Gc<__il::Il2CppArray<u32>>, ciulU: __il::ByRefMut<i32>);
            inst fn ToDecimal() -> crate::System::Decimal;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TrimTrailingZeros();
            static fn UIntFromByteArray(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> u32;
            inst fn _ctor(data: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, trim: bool) = ".ctor";
            inst fn get_IsPositive() -> bool;
        }
    }
}
