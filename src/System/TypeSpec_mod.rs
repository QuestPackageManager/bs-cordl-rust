use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeSpec")]
cordl_type! {
    #[il2cpp("System", "TypeSpec", feature = "System+TypeSpec")]
    class TypeSpec: __il::Il2CppObject {
        fields {
            pub name: __il::Gc<crate::System::TypeIdentifier>,
            pub assembly_name: __il::Gc<__il::Il2CppString>,
            pub nested: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::TypeIdentifier>>>,
            pub generic_params: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::TypeSpec>>>,
            pub modifier_spec: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::ModifierSpec>>>,
            pub is_byref: bool,
            pub display_fullname: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+TypeSpec+DisplayNameFormat")]
            pub DisplayNameFormat = crate::System::TypeSpec_DisplayNameFormat;
        }
        methods {
            inst fn AddModifier(md: __il::Gc<crate::System::ModifierSpec>);
            inst fn AddName(type_name: __il::Gc<__il::Il2CppString>);
            static fn BoundCheck(idx: i32, s: __il::Gc<__il::Il2CppString>);
            inst fn GetDisplayFullName(flags: crate::System::TypeSpec_DisplayNameFormat) -> __il::Gc<__il::Il2CppString>;
            inst fn GetModifierString(sb: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<crate::System::Text::StringBuilder>;
            ctor fn New();
            static fn Parse_ByRefMut__cordl_bool__cordl_bool1(name: __il::Gc<__il::Il2CppString>, p: __il::ByRefMut<i32>, is_recurse: bool, allow_aqn: bool) -> __il::Gc<crate::System::TypeSpec> = "Parse";
            static fn Parse_Il2CppString0(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::TypeSpec> = "Parse";
            static fn ParsedTypeIdentifier(displayName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::TypeIdentifier>;
            inst fn Resolve(assemblyResolver: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Reflection::AssemblyName>, __il::Gc<crate::System::Reflection::Assembly>>>, typeResolver: __il::Gc<crate::System::Func_4<__il::Gc<crate::System::Reflection::Assembly>, __il::Gc<__il::Il2CppString>, bool, __il::Gc<crate::System::Type>>>, throwOnError: bool, ignoreCase: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Type>;
            static fn SkipSpace(name: __il::Gc<__il::Il2CppString>, pos: __il::ByRefMut<i32>);
            static fn UnescapeInternalName(displayName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_DisplayFullName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_HasModifiers() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+TypeSpec+DisplayNameFormat")]
cordl_type! {
    #[il2cpp("System", "TypeSpec/DisplayNameFormat")]
    enum TypeSpec_DisplayNameFormat: i32 {
        Default = 0i32,
        NO_MODIFIERS = 2i32,
        WANT_ASSEMBLY = 1i32,
    }
}
