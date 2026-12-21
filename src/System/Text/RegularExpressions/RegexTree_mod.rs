use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexTree")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexTree", feature = "System+Text+RegularExpressions+RegexTree")]
    class RegexTree: __il::Il2CppObject {
        fields {
            pub Root: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>,
            pub Caps: __il::Gc<crate::System::Collections::Hashtable>,
            pub CapNumList: __il::Gc<__il::Il2CppArray<i32>>,
            pub CapTop: i32,
            pub CapNames: __il::Gc<crate::System::Collections::Hashtable>,
            pub CapsList: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub Options: crate::System::Text::RegularExpressions::RegexOptions,
        }
        methods {
            ctor fn New(root: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>, caps: __il::Gc<crate::System::Collections::Hashtable>, capNumList: __il::Gc<__il::Il2CppArray<i32>>, capTop: i32, capNames: __il::Gc<crate::System::Collections::Hashtable>, capsList: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, options: crate::System::Text::RegularExpressions::RegexOptions);
            inst fn _ctor(root: __il::Gc<crate::System::Text::RegularExpressions::RegexNode>, caps: __il::Gc<crate::System::Collections::Hashtable>, capNumList: __il::Gc<__il::Il2CppArray<i32>>, capTop: i32, capNames: __il::Gc<crate::System::Collections::Hashtable>, capsList: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, options: crate::System::Text::RegularExpressions::RegexOptions) = ".ctor";
        }
    }
}
