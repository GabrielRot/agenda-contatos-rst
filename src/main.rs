    fn main() {
        struct Contato {
            nome: String,
            telefone: String,
        }

        struct Agenda {
            contatos: Vec<Contato>,
        }

        impl Agenda {

            fn adicionar_contato(&mut self, nome: String, telefone: String) {
                self.contatos.push(Contato {
                    nome: nome,
                    telefone: telefone,
                });
            }

            fn listar_contatos(&self) {
                let mut i = 0;

                for contato in self.contatos.iter() {
                    i += 1;

                    println!("{}\n  Nome: {}\n  Telefone: {}\n", i, contato.nome, contato.telefone);
                }
            }

        }

        let mut agenda = Agenda {
            contatos: Vec::new()
        };

        agenda.adicionar_contato(String::from("Maria"), String::from("18 99442-1214"));
        agenda.adicionar_contato(String::from("João"), String::from("18 99245-2515"));

        agenda.listar_contatos();

    }
