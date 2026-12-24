use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ExpressionParser")]
cordl_type! {
    #[il2cpp("System.Data", "ExpressionParser", feature = "System+Data+ExpressionParser")]
    class ExpressionParser: __il::Il2CppObject {
        fields {
            pub _escape: __il::Il2CppChar,
            pub _decimalSeparator: __il::Il2CppChar,
            pub _listSeparator: __il::Il2CppChar,
            pub _exponentL: __il::Il2CppChar,
            pub _exponentU: __il::Il2CppChar,
            pub _text: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub _pos: i32,
            pub _start: i32,
            pub _token: crate::System::Data::Tokens,
            pub _op: i32,
            pub _ops: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::OperatorInfo>>>,
            pub _topOperator: i32,
            pub _topNode: i32,
            pub _table: __il::Gc<crate::System::Data::DataTable>,
            pub _nodeStack: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Data::ExpressionNode>>>,
            pub _prevOperand: i32,
            pub _expression: __il::Gc<crate::System::Data::ExpressionNode>,
        }
        types {
            #[cfg(feature = "System+Data+ExpressionParser+ReservedWords")]
            pub ReservedWords = crate::System::Data::ExpressionParser_ReservedWords;
        }
        methods {
            inst fn BuildExpression(pri: i32);
            inst fn CheckToken(token: crate::System::Data::Tokens);
            inst fn IsAlpha(ch: __il::Il2CppChar) -> bool;
            inst fn IsAlphaNumeric(ch: __il::Il2CppChar) -> bool;
            inst fn IsDigit(ch: __il::Il2CppChar) -> bool;
            inst fn IsWhiteSpace(ch: __il::Il2CppChar) -> bool;
            inst fn LoadExpression(data: __il::Gc<__il::Il2CppString>);
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>);
            inst fn NodePeek() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn NodePop() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn NodePush(node: __il::Gc<crate::System::Data::ExpressionNode>);
            inst fn Parse() -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn ParseAggregateArgument(aggregate: crate::System::Data::FunctionId) -> __il::Gc<crate::System::Data::ExpressionNode>;
            inst fn Scan() -> crate::System::Data::Tokens;
            inst fn ScanBinaryConstant();
            inst fn ScanDate();
            inst fn ScanName_0() = "ScanName";
            inst fn ScanName_Il2CppChar_Il2CppChar_Il2CppString1(chEnd: __il::Il2CppChar, esc: __il::Il2CppChar, charsToEscape: __il::Gc<__il::Il2CppString>) = "ScanName";
            inst fn ScanNumeric();
            inst fn ScanReserved();
            inst fn ScanString(escape: __il::Il2CppChar);
            inst fn ScanToken(token: crate::System::Data::Tokens);
            inst fn ScanWhite();
            inst fn StartScan();
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+ExpressionParser+ReservedWords")]
cordl_type! {
    #[il2cpp("System.Data", "ExpressionParser/ReservedWords", feature = "System+Data+ExpressionParser+ReservedWords")]
    struct ExpressionParser_ReservedWords {
        fields {
            pub _word: __il::Gc<__il::Il2CppString>,
            pub _token: crate::System::Data::Tokens,
            pub _op: i32,
        }
        methods {
            inst fn _ctor(word: __il::Gc<__il::Il2CppString>, token: crate::System::Data::Tokens, op: i32) = ".ctor";
        }
    }
}
