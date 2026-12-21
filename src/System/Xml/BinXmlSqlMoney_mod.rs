use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+BinXmlSqlMoney")]
cordl_type! {
    #[il2cpp("System.Xml", "BinXmlSqlMoney", feature = "System+Xml+BinXmlSqlMoney")]
    struct BinXmlSqlMoney {
        fields {
            pub data: i64,
        }
        methods {
            inst fn ToDecimal() -> crate::System::Decimal;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_i32_0(v: i32) = ".ctor";
            inst fn _ctor_i64_1(v: i64) = ".ctor";
        }
    }
}
