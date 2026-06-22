# 🚀 Carteira de Investimentos Fullstack - Rust (DIO Bootcamp)

Esta é uma aplicação fullstack completa desenvolvida em Rust para gerenciar e acompanhar investimentos em ativos financeiros. O projeto foi evoluído a partir da base fornecida no bootcamp de Rust da DIO (Digital Innovation One).

---

## 📋 O que o projeto faz

A aplicação permite que pessoas usuárias:
1. **Criem contas e façam login** (com persistência via cookies e JWT).
2. **Gerenciem ativos do mercado** (cadastrando novos ativos com nome e valor unitário).
3. **Gerenciem sua própria carteira de investimentos (Dashboard)**:
   - Acompanhamento do patrimônio total acumulado e diversificação.
   - Registro de transações (compra e venda de ativos).
   - Tabela detalhada de ativos com quantidade, preço médio/atual e valor total investido por ativo.
   - Gráfico visual interativo de alocação de ativos (distribuição percentual do portfólio).

---

## 🛠️ Tecnologias Utilizadas

- **Linguagem**: [Rust](https://www.rust-lang.org/) (edição 2024)
- **Backend / Router**: [Axum](https://github.com/tokio-rs/axum) (v0.8)
- **Banco de Dados**: [PostgreSQL](https://www.postgresql.org/) (via [SQLx](https://github.com/launchbadge/sqlx) v0.8 com consultas validadas em tempo de compilação)
- **Engine de Templates**: [Askama](https://github.com/djc/askama) (HTML compilado em tempo de compilação)
- **Estilização**: [Tailwind CSS](https://tailwindcss.com/) (Interface responsiva, moderna e no estilo Dark Mode)
- **Autenticação**: Cookies HTTP-only, JWT (`jwt-simple`) e hashing de senhas com `password-auth`
- **Infraestrutura**: [Docker](https://www.docker.com/) e [Docker Compose](https://docs.docker.com/compose/)

---

## ✨ Melhorias Implementadas

A partir da base simples fornecida, as seguintes melhorias foram implementadas:
1. **Controle de Carteira por Usuário no Banco de Dados**:
   - Criação da tabela `user_assets` relacionando usuários a seus ativos.
   - Armazenamento persistente de quantidades fracionadas adquiridas de cada ativo.
2. **Dashboard Visual Premium**:
   - Desenvolvido um painel web no estilo Dark Mode com Glassmorphism (efeito vidro desfocado) e bordas neon discretas.
   - Cards de resumo contendo: Patrimônio Total, Quantidade de Ativos Diferentes e Status do Sistema.
   - Gráfico de Alocação de Ativos: Uma barra de progresso colorida e segmentada que mostra dinamicamente qual porcentagem de sua carteira está em cada ativo.
3. **Interatividade no Frontend (Formulários)**:
   - Formulário para registrar compras/vendas de ativos existentes utilizando dropdown de seleção e campos numéricos.
   - Formulário para cadastrar novos ativos no mercado.
   - Botão para efetuar logout e limpar a sessão com segurança.
4. **Execução Automática de Migrações**:
   - Configurado o backend Rust para rodar as migrações SQLx (`sqlx::migrate!().run()`) de forma totalmente automática na inicialização da aplicação, sem necessidade de ferramentas externas ou CLI adicionais.
5. **Integração Completa no Docker**:
   - Configuração de um `Dockerfile` de desenvolvimento que otimiza o cache de dependências e roda o Axum.
   - Atualização do `compose.yml` para rodar o banco de dados e a aplicação web de forma integrada, com mecanismos de `healthcheck` que garantem que a aplicação web só inicie após o banco de dados estar 100% pronto para aceitar conexões.
6. **Novos Testes Automatizados**:
   - Criação de testes de integração ponta a ponta (`test_user_assets_workflow`) que validam a lógica de criação de usuário, compra de ativos e cálculo de saldos acumulados.

---

## 🚀 Como Executar a Aplicação

Graças à conteinerização do projeto, você só precisa do Docker e do Docker Compose instalados no seu computador.

1. Abra o terminal no diretório do projeto (`C:\dev\rust-fullstack-carteira-investimentos`).
2. Execute o comando para compilar e iniciar todos os serviços:
   ```bash
   docker compose up --build
   ```
3. A aplicação estará disponível em seu navegador no endereço:
   - **http://localhost:3000**
4. Para parar a execução:
   ```bash
   docker compose down
   ```

---

## 🧪 Como Testar a Aplicação

### 1. Testes Automatizados (Integração e Unitários)
Você pode rodar toda a suíte de testes da aplicação (incluindo o novo teste de fluxo de carteira) isoladamente dentro do container Docker:
```bash
docker compose run --rm web cargo test
```

### 2. Fluxo Manual Recomendado
1. Acesse `http://localhost:3000`. Você será redirecionado para a tela de Login.
2. Digite um nome de usuário e senha de sua escolha. *Obs: Como o sistema possui registro automático, se o usuário não existir ele será cadastrado e logado imediatamente!*
3. No painel principal (Dashboard), você verá o seu Patrimônio Total zerado.
4. Vá em **Cadastrar Novo Ativo** e adicione alguns ativos, por exemplo:
   - Nome: `Bitcoin`, Preço: `320000.00`
   - Nome: `Ethereum`, Preço: `18000.00`
   - Nome: `Ações Petrobras`, Preço: `38.50`
5. Na seção **Registrar Transação**, escolha um dos ativos recém-cadastrados, insira a quantidade desejada (ex: `1.5`) e clique em **Confirmar**.
6. Veja o gráfico de alocação de ativos e a tabela se atualizarem dinamicamente com o novo patrimônio total e as porcentagens correspondentes.
7. Experimente registrar uma transação com valor negativo (ex: `-0.5`) para simular uma venda de ativo.
8. Clique em **Sair** no menu superior direito para validar que o logout limpa o cookie JWT da sessão.

---

## 🧠 O que Aprendi Durante o Desafio

- **Desenvolvimento Fullstack em Rust**: Entendi como integrar rotas Axum com templates HTML compilados de forma estática no binário através do Askama.
- **Relacionamentos em SQL e Bancos Relacionais**: Pratiquei modelagem relacional avançada relacionando tabelas de usuários e ativos no PostgreSQL.
- **Segurança e Fluxo de Autenticação**: Consolidação de conhecimento em proteção de rotas com cookies criptografados e JWT no ecossistema Rust.
- **Orquestração com Docker**: Aprendi a gerenciar a ordem de boot de múltiplos containers usando `healthcheck` e a criar ambientes de desenvolvimento e teste perfeitamente reprodutíveis.
- **Robustez com Testes no Rust**: A importância de validar regras de negócio no banco usando testes transacionais com a macro `#[sqlx::test]`.
