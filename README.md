# Reconciliation — Conciliador BTG x Financisto

Ferramenta de linha de comando desenvolvida em **Rust** para automatizar a conciliação financeira entre o extrato/fatura do cartão de crédito do **Banco BTG Pactual** (formato Excel) e os lançamentos exportados do aplicativo **Financisto** (formato CSV).

## Objetivo

Eliminar a conferência manual linha a linha entre a fatura do cartão e o controle de gastos pessoal no celular, identificando rapidamente lançamentos correspondentes, divergências de data, diferenças de centavos e registros ausentes em qualquer uma das fontes.

## Como Funciona

O programa cruza os registros da planilha gerada pelo **Banco BTG** com o arquivo exportado pelo **Financisto**, classificando cada transação por ordem de prioridade:

1. **Exato:** Data e valor idênticos em ambas as fontes.
2. **Data Próxima:** Mesmo valor, com diferença de até 3 dias entre a data do lançamento no aplicativo e a data de processamento na fatura.
3. **Data Diferente:** Mesmo valor, porém em datas distintas (comum em compras parceladas ou lançamentos retroativos).
4. **Diferença de Centavos:** Pequena variação de valor dentro da tolerância configurada.
5. **Não Encontrado:** Lançamentos presentes na fatura do cartão que ainda não foram registrados no Financisto.

## Tecnologias Utilizadas

- **Rust** — Processamento rápido, seguro e sem dependências externas em tempo de execução.
- **Excel / CSV** — Leitura e cruzamento estruturado dos relatórios financeiros.

## Uso

1. Exporte a fatura ou extrato do cartão no aplicativo/portal do **Banco BTG** em formato Excel (`.xlsx`/`.xls`).
2. Exporte o backup/relatório de transações do **Financisto** em formato `.csv`.
3. Execute o conciliador informando os arquivos de entrada para gerar o relatório de conferência.
