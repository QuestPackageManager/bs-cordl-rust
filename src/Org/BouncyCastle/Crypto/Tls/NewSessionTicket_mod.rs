use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+NewSessionTicket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "NewSessionTicket", feature = "Org+BouncyCastle+Crypto+Tls+NewSessionTicket")]
    class NewSessionTicket: __il::Il2CppObject {
        fields {
            pub mTicketLifetimeHint: i64,
            pub mTicket: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(6) fn Encode(output: __il::Gc<crate::System::IO::Stream>);
            ctor fn New(ticketLifetimeHint: i64, ticket: __il::Gc<__il::Il2CppArray<u8>>);
            static fn Parse(input: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::NewSessionTicket>;
            inst fn _ctor(ticketLifetimeHint: i64, ticket: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(5) fn get_Ticket() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(4) fn get_TicketLifetimeHint() -> i64;
        }
    }
}
