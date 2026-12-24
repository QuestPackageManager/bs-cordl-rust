use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexNode")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexNode", feature = "System+Text+RegularExpressions+RegexNode")]
    class RegexNode: __il::Il2CppObject {
        fields {
            pub NType: i32,
            pub Children: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Text::RegularExpressions::RegexNode>>>,
            pub Str: __il::Gc<__il::Il2CppString>,
            pub Ch: __il::Il2CppChar,
            pub M: i32,
            pub N: i32,
            pub Options: crate::System::Text::RegularExpressions::RegexOptions,
            pub Next: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>,
        }
        methods {
            inst fn AddChild(newChild: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>);
            inst fn Child(i: i32) -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ChildCount() -> i32;
            inst fn MakeQuantifier(lazy: bool, min: i32, max: i32) -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn MakeRep(_cordl_type: i32, min: i32, max: i32);
            ctor fn New_Il2CppChar1(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions, ch: __il::Il2CppChar);
            ctor fn New_Il2CppString2(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions, str: __il::Gc<__il::Il2CppString>);
            ctor fn New_i32_3(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions, m: i32);
            ctor fn New_i32_RegexOptions0(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions);
            ctor fn New_i32_i32_4(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions, m: i32, n: i32);
            inst fn Reduce() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ReduceAlternation() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ReduceConcatenation() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ReduceGroup() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ReduceRep() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ReduceSet() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn ReverseLeft() -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn StripEnation(emptyType: i32) -> __il::Gc<crate::System::Text::RegularExpressions::RegexNode>;
            inst fn Type() -> i32;
            inst fn UseOptionR() -> bool;
            inst fn _ctor_Il2CppChar1(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions, ch: __il::Il2CppChar) = ".ctor";
            inst fn _ctor_Il2CppString2(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions, str: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_i32_3(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions, m: i32) = ".ctor";
            inst fn _ctor_i32_RegexOptions0(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions) = ".ctor";
            inst fn _ctor_i32_i32_4(_cordl_type: i32, options: crate::System::Text::RegularExpressions::RegexOptions, m: i32, n: i32) = ".ctor";
        }
    }
}
