use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+BinaryNode")]
cordl_type! {
    #[il2cpp("System.Data", "BinaryNode", feature = "System+Data+BinaryNode")]
    class BinaryNode: crate::System::Data::ExpressionNode {
        fields {
            pub _op: i32,
            pub _left: __il::Gc<crate::System::Data::ExpressionNode>,
            pub _right: __il::Gc<crate::System::Data::ExpressionNode>,
        }
        types {
            #[cfg(feature = "System+Data+BinaryNode+DataTypePrecedence")]
            pub DataTypePrecedence = crate::System::Data::BinaryNode_DataTypePrecedence;
        }
        methods {
            inst fn BinaryCompare_CompareInfo1(vLeft: __il::Gc<__il::Il2CppObject>, vRight: __il::Gc<__il::Il2CppObject>, resultType: crate::System::Data::Common::StorageType, op: i32, comparer: __il::Gc<crate::System::Globalization::CompareInfo>) -> i32 = "BinaryCompare";
            inst fn BinaryCompare_Il2CppObject_Il2CppObject_StorageType_i32_0(vLeft: __il::Gc<__il::Il2CppObject>, vRight: __il::Gc<__il::Il2CppObject>, resultType: crate::System::Data::Common::StorageType, op: i32) -> i32 = "BinaryCompare";
            virtual(5) fn Bind(table: __il::Gc<crate::System::Data::DataTable>, list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Data::DataColumn>>>);
            virtual(14) fn DependsOn(column: __il::Gc<crate::System::Data::DataColumn>) -> bool;
            inst fn EvalBinaryOp(op: i32, left: __il::Gc<crate::System::Data::ExpressionNode>, right: __il::Gc<crate::System::Data::ExpressionNode>, row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion, recordNos: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(6) fn Eval_0() -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(7) fn Eval_DataRow_DataRowVersion1(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject> = "Eval";
            static fn Eval_ExpressionNode_DataRow_DataRowVersion_Il2CppArray3(expr: __il::Gc<crate::System::Data::ExpressionNode>, row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion, recordNos: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "Eval";
            virtual(8) fn Eval_Il2CppArray2(recordNos: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppObject> = "Eval";
            inst fn GetPrecedence(storageType: crate::System::Data::Common::StorageType) -> crate::System::Data::BinaryNode_DataTypePrecedence;
            static fn GetPrecedenceType(code: crate::System::Data::BinaryNode_DataTypePrecedence) -> crate::System::Data::Common::StorageType;
            virtual(11) fn HasLocalAggregate() -> bool;
            virtual(12) fn HasRemoteAggregate() -> bool;
            virtual(9) fn IsConstant() -> bool;
            inst fn IsMixed(left: crate::System::Data::Common::StorageType, right: crate::System::Data::Common::StorageType) -> bool;
            inst fn IsMixedSql(left: crate::System::Data::Common::StorageType, right: crate::System::Data::Common::StorageType) -> bool;
            virtual(10) fn IsTableConstant() -> bool;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>, op: i32, left: __il::Gc<crate::System::Data::ExpressionNode>, right: __il::Gc<crate::System::Data::ExpressionNode>);
            virtual(13) fn Optimize() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn ResultSqlType(left: crate::System::Data::Common::StorageType, right: crate::System::Data::Common::StorageType, lc: bool, rc: bool, op: i32) -> crate::System::Data::Common::StorageType;
            inst fn ResultType(left: crate::System::Data::Common::StorageType, right: crate::System::Data::Common::StorageType, lc: bool, rc: bool, op: i32) -> crate::System::Data::Common::StorageType;
            inst fn SetTypeMismatchError(op: i32, left: __il::Gc<crate::System::Type>, right: __il::Gc<crate::System::Type>);
            inst fn SqlResultType(typeCode: i32) -> i32;
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>, op: i32, left: __il::Gc<crate::System::Data::ExpressionNode>, right: __il::Gc<crate::System::Data::ExpressionNode>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+BinaryNode+DataTypePrecedence")]
cordl_type! {
    #[il2cpp("System.Data", "BinaryNode/DataTypePrecedence")]
    enum BinaryNode_DataTypePrecedence: i32 {
        Boolean = -2i32,
        Byte = 3i32,
        Char = -8i32,
        DateTime = 23i32,
        DateTimeOffset = 24i32,
        Decimal = 14i32,
        Double = 18i32,
        Error = 0i32,
        Int16 = 4i32,
        Int32 = 7i32,
        Int64 = 10i32,
        SByte = 1i32,
        Single = 16i32,
        SqlBinary = -10i32,
        SqlBoolean = -1i32,
        SqlByte = 2i32,
        SqlBytes = -9i32,
        SqlChars = -7i32,
        SqlDateTime = 25i32,
        SqlDecimal = 15i32,
        SqlDouble = 19i32,
        SqlGuid = -3i32,
        SqlInt16 = 5i32,
        SqlInt32 = 8i32,
        SqlInt64 = 11i32,
        SqlMoney = 13i32,
        SqlSingle = 17i32,
        SqlString = -4i32,
        SqlXml = -6i32,
        String = -5i32,
        TimeSpan = 20i32,
        UInt16 = 6i32,
        UInt32 = 9i32,
        UInt64 = 12i32,
    }
}
