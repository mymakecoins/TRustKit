# Transcrições dos sete Reels — tradução para português

Tradução do áudio original em inglês, com marcações de tempo. Nomes de marcas, ferramentas e termos técnicos foram mantidos.

## 1 de 7

[Assistir ao Reel](https://www.instagram.com/youraveragetechbro/reel/Ddjc038x7YX/)

[00:00.2 - 00:10.3] Eu faço merge de alterações no código sem revisar o código manualmente. Parece loucura, mas, seguindo esse processo bem específico que vou compartilhar com vocês, consigo fazer merge do código com confiança sem revisar o código manualmente
[00:10.3 - 00:16.3] toda vez, porque sei que o código foi testado exaustivamente e que já ficou comprovado que funciona corretamente.
[00:16.3 - 00:26.3] Este é o vídeo um de sete da minha série “Como se tornar um desenvolvedor nativo de AI 10X”, em que eu, ex-engenheiro de uma grande empresa de tecnologia e agora fundador de uma startup com mais de 50.000 usuários, que fatura mais de 100 mil
[00:26.3 - 00:36.4] em ARR, faz em média 30 PRs por dia e, só neste ano de 2026, já entregou mais de 3.600 PRs — e ainda estamos em setembro —, falo sobre algumas mudanças que fiz
[00:36.4 - 00:39.4] no meu fluxo de trabalho para me tornar um desenvolvedor nativo de AI fora de série.
[00:39.4 - 00:47.8] A maioria dos devs que usa AI costuma deixar a AI escrever o código e depois ainda vai lá testar manualmente todas as alterações para garantir que tudo funciona.
[00:47.8 - 00:57.8] Mas, com a evolução dos modelos que usam o navegador e o computador, sempre que posso, em vez de testar o app manualmente, eu simplesmente escrevo instruções de verificação bem detalhadas para o meu app, em
[00:57.8 - 01:03.7] uma enorme pasta de skills que ensina os modelos a usar e interagir com diferentes partes da minha aplicação.
[01:03.7 - 01:13.7] Assim, sempre que peço ao modelo para fazer uma alteração em uma parte específica do meu app, ele consegue ler as instruções de teste, executar os testes e verificar se as alterações que pedi realmente funcionam.
[01:13.7 - 01:18.5] Só precisa de verificação, e eu tenho usado uma ferramenta chamada PStack para isso.
[01:18.5 - 01:28.7] O PStack é um plugin de skills de programação que reúne várias outras skills, mas eu o uso principalmente para as skills create verification e maintain verification.
[01:28.7 - 01:38.7] Depois, no final, antes de criar o PR, eu executo essas duas skills para atualizar e criar novas instruções de teste na minha aplicação, para que os futuros modelos de AI saibam como
[01:38.7 - 01:43.1] testar e verificar as diferentes partes do meu app e mantenham as instruções de teste atualizadas.
[01:43.1 - 01:48.8] Se você comentar PStack aqui embaixo, eu envio um link para o plugin PStack, para você poder usar essa skill também.
[01:48.8 - 01:58.9] E, quando você combina essas skills de verificação que escreve com ferramentas como Cursor e Devin — não é publicidade, aliás —, essas ferramentas, Cursor e Devin, têm um recurso muito bom que grava
[01:58.9 - 02:02.7] o modelo usando o computador para testar sua aplicação.
[02:02.7 - 02:13.0] Então, se você fizer uma alteração na UI, o Cursor e o Devin deixam o modelo fazer o trabalho dele, testar, gravar a interação do modelo com a sua aplicação e enviar essa gravação e uma captura de tela,
[02:13.0 - 02:17.6] para que você possa revisar manualmente as capturas de tela e as gravações e garantir que tudo realmente funciona.
[02:17.6 - 02:20.5] Aqui está um exemplo de teste que fiz na minha própria startup, a Yorbi.
[02:20.5 - 02:30.6] É uma ferramenta de marketing em redes sociais nativa de AI. Pedi a um agente na nuvem do Cursor para adicionar um novo recurso ao nosso recurso AI content studio, que é o nosso principal recurso e permite que startups criem conteúdo de marketing para redes sociais
[02:30.6 - 02:32.0] e divulguem suas ferramentas.
[02:32.0 - 02:42.0] Durante o processo de desenvolvimento e teste, ele me enviou essas capturas de tela como prova das alterações que fez. Achei que estava tudo certo e pude fazer merge daquele PR com confiança, sem me envolver no processo de
[02:42.0 - 02:44.2] teste ou verificação.
[02:44.2 - 02:54.2] Essas skills de verificação serão especialmente úteis no próximo vídeo desta série, em que vou explicar melhor todo o meu sistema: como deixo os agentes escrever, revisar e validar o código e até fazer merge
[02:54.2 - 02:56.5] sem que eu precise me envolver em nenhuma etapa do processo.

## 2 de 7

[Assistir ao Reel](https://www.instagram.com/youraveragetechbro/reel/DdrDDY6Rf4h/)

[00:00.2 - 00:10.2] Eu deixo meus agentes de programação fazerem merge de código por conta própria, sem eu revisar o código, e quero mostrar meu processo passo a passo de como faço isso, mantendo a confiança de que os agentes de AI estão fazendo merge de código
[00:10.2 - 00:13.0] de alta qualidade, sem causar bugs ou regressões.
[00:13.0 - 00:21.8] Este é o vídeo dois de sete da minha série “Como se tornar um desenvolvedor nativo de AI 10X” e, no vídeo um, falei sobre a importância de criar boas habilidades de validação e verificação.
[00:21.8 - 00:32.1] Porque, com boas habilidades de validação e verificação, seu modelo pode usar seu app e testar as mudanças que faz. Isso permite que você, desenvolvedor humano, não precise se envolver no processo de testes e validação
[00:32.1 - 00:35.0] e também delegue essa parte do processo de desenvolvimento ao seu modelo.
[00:35.0 - 00:45.1] Isso é útil quando você está supervisionando as mudanças que seu agente está fazendo, mas é ainda mais útil quando você consegue configurar uma forma autônoma para seus agentes desenvolverem, testarem e fazerem merge de funcionalidades em seu
[00:45.1 - 00:46.7] lugar, sem que você precise se envolver.
[00:46.7 - 00:56.8] Eu sei que isso parece uma loucura, e com certeza não deixo agentes fazerem isso com todas as funcionalidades, mas deixo os modelos cuidarem disso quando a funcionalidade que estou tentando desenvolver tem um estado anterior e um
[00:56.8 - 01:01.8] estado posterior muito bem definidos. Muitas vezes, são pequenas mudanças em funcionalidades, correções de bugs ou de erros.
[01:01.8 - 01:07.9] Então, aqui está meu processo em quatro etapas para criar exatamente esse time autônomo de engenharia usando meus agentes de AI.
[01:07.9 - 01:13.4] A primeira etapa é fornecer todo o contexto ao modelo, e ele precisa verificar o comportamento anterior.
[01:13.4 - 01:23.4] No caso de lidar com um erro, pegue o erro com dados reais de produção, clone-o do ambiente de produção para sua instância local de testes e peça ao modelo que verifique se consegue reproduzir o erro original que foi
[01:23.4 - 01:23.8] gerado.
[01:23.8 - 01:33.9] Depois que consegue verificar e reproduzir o erro original, o modelo passa à segunda etapa do processo: corrigir o erro com código, usando exatamente os dados de produção que causaram o erro originalmente,
[01:33.9 - 01:41.3] não dados fictícios, mas dados reais de produção e a instância real de produção, para garantir que o ambiente de testes e desenvolvimento seja o mais realista possível.
[01:41.3 - 01:50.2] Na terceira etapa, o modelo analisa todas as habilidades de verificação que escrevi no meu app para confirmar que a correção e o comportamento correto realmente funcionam.
[01:50.2 - 01:53.9] O modelo não está apenas chutando ou executando casos de teste para verificar se funciona.
[01:53.9 - 02:04.0] Não, ele inicia uma instância local de desenvolvimento ad hoc do aplicativo real, usa o app, verifica se de fato funciona, tira capturas de tela e as envia para o PR no GitHub como prova
[02:04.0 - 02:05.0] de que realmente funciona.
[02:05.0 - 02:15.1] E, para validar ainda mais, peço que outros modelos, de tipos diferentes, revisem esse PR. Só quando os três modelos — o modelo original que implementou a mudança e os dois modelos revisores — concordam que está tudo
[02:15.1 - 02:17.8] certo, o modelo pode fazer merge por conta própria, sem que eu me envolva.
[02:17.8 - 02:23.9] E pense bem: se um modelo seguir exatamente esse processo passo a passo, quanto mais você realmente tem a ganhar revisando o código?
[02:23.9 - 02:34.1] Se tem alguma coisa, acho que é mais aquela tranquilidade psicológica de saber o que está acontecendo. Mas pense em como você trabalha numa grande empresa de tecnologia, com um grande time de engenharia: você simplesmente confia que outro colega, que também
[02:34.1 - 02:39.8] revisa seu código, tem contexto suficiente e pode aprová-lo com confiança para fazer merge do PR.
[02:39.8 - 02:42.6] Não é diferente de usar agentes para fazer isso em vez de pessoas.
[02:42.6 - 02:52.7] Meu tempo neste vídeo está acabando, por isso, no próximo vídeo, quero explicar melhor como implemento tudo isso na minha própria stack de tecnologia e como uso todos os conceitos que abordamos no vídeo um e
[02:52.7 - 02:58.2] no vídeo dois para criar um engenheiro de software de plantão 24 horas por dia, 7 dias por semana, que corrige bugs para mim enquanto durmo.

## 3 de 7

[Assistir ao Reel](https://www.instagram.com/youraveragetechbro/reel/Dd4EU7ORjOK/)

[00:00.1 - 00:06.1] Não tem gente suficiente falando sobre agentes de codificação na nuvem, mas, na minha opinião, eles são o maior avanço em produtividade para desenvolvedores que existe.
[00:06.1 - 00:16.1] Este é o vídeo três de sete da minha série How to Become a 10X AI Native Developer e, nos dois primeiros vídeos, falei sobre criar habilidades de validação e verificação para permitir que o modelo de AI realmente vá lá
[00:16.1 - 00:26.2] e teste se as alterações que está fazendo estão funcionando, e sobre como você pode aproveitar essas habilidades de verificação para permitir que modelos de AI escrevam o código, testem o código e até validem o código e façam o merge do código por conta
[00:26.2 - 00:28.1] própria, sem você precisar participar do processo.
[00:28.1 - 00:35.6] E é bem provável que, se você é um desenvolvedor pensando em usar esse tipo de ferramenta no seu conjunto de ferramentas de codificação, provavelmente vai fazer isso com agentes paralelos usando GitHub worktrees.
[00:35.6 - 00:40.4] Até agora, GitHub worktrees eram meio que o método padrão para trabalhar em várias tarefas ao mesmo tempo.
[00:40.4 - 00:50.4] E, caso você não saiba o que são, basicamente, GitHub worktrees criam uma cópia inteira do seu repositório e a clonam em um diretório próprio. Assim, isso permite que os agentes e você trabalhem em várias tarefas ao mesmo tempo,
[00:50.4 - 00:57.8] em bases de código completamente isoladas, então as alterações que um agente faz em uma worktree não entram em conflito com as alterações que ele faz na outra worktree.
[00:57.8 - 01:03.6] E isso funciona para trabalhar em várias tarefas paralelas ao mesmo tempo, mas tem limitações, especialmente se você comparar com agentes na nuvem.
[01:03.6 - 01:13.8] Por exemplo, com a ferramenta que estou criando, chamada Yorbi, uma plataforma de marketing em redes sociais com AI, projetada para startups que querem fazer marketing nas redes sociais, usamos o Supabase para gerenciar nosso banco de dados e autenticação
[01:13.8 - 01:14.7] na camada de backend.
[01:14.7 - 01:23.6] E, para desenvolvimento local, usamos uma instância local de desenvolvimento do Supabase, que então altera o esquema das tabelas para podermos trabalhar em recursos totalmente novos.
[01:23.6 - 01:33.6] Mas digamos que você esteja trabalhando em duas worktrees separadas que estão alterando o esquema das tabelas de forma independente. Elas vão ficar sobrescrevendo as alterações uma da outra o tempo todo. Então, mesmo usando worktrees, na verdade, ficamos limitados
[01:33.6 - 01:35.9] a trabalhar em apenas uma tarefa por vez.
[01:35.9 - 01:44.0] Mas os agentes de codificação na nuvem resolvem esse problema, porque são iniciados em segundo plano em uma máquina virtual e recebem seu próprio ambiente de desktop, totalmente dedicado.
[01:44.0 - 01:54.1] Eu, pessoalmente, gosto muito de usar o Cursor para meus agentes na nuvem, não é publi de jeito nenhum, e existem outras ferramentas populares de codificação com AI, como Devin, que também oferecem agentes de codificação na nuvem. E não ficaria surpreso se Claude e Codex também lançassem
[01:54.1 - 01:56.2] suas próprias versões disso nos próximos meses.
[01:56.2 - 02:01.1] Mas dá para ver aqui que tenho esses dois agentes na nuvem funcionando separadamente, e há um botão Open Desktop.
[02:01.1 - 02:07.9] Então você pode clicar nele, e este é um ambiente de desktop totalmente dedicado, ao qual este agente de codificação na nuvem tem acesso.
[02:07.9 - 02:18.0] Da mesma forma, se eu for até este outro agente de codificação na nuvem e abrir o ambiente de desktop dele, este também é um ambiente de desktop totalmente dedicado para aquele outro agente de codificação, com sua própria instância local do Supabase
[02:18.0 - 02:28.0] e sua própria instância de desenvolvimento local. Assim, ele pode fazer alterações no código e também no esquema do banco de dados sem sobrescrever nenhuma alteração. E nenhum código nem esquema de tabela será
[02:28.0 - 02:32.6] sobrescrito, porque cada alteração no código é feita em seu próprio computador na nuvem.
[02:32.6 - 02:39.1] Então, usando agentes de codificação na nuvem, realmente não há limite para quantos agentes de codificação e tarefas você pode executar em paralelo.
[02:39.1 - 02:49.2] Estou ficando sem tempo neste vídeo, mas, na próxima parte desta série, vamos juntar tudo: as habilidades de verificação, fazer um agente de AI validar, testar e fazer merge de PRs por conta própria, e os agentes de codificação na nuvem. Vou mostrar para você
[02:49.2 - 02:53.7] como criar seu próprio engenheiro de plantão 24 horas por dia, 7 dias por semana, que corrige bugs para você enquanto dorme.

## 4 de 7

[Assistir ao Reel](https://www.instagram.com/youraveragetechbro/reel/DeHphfnxfZg/)

[00:00.1 - 00:06.4] Criei um engenheiro de plantão com AI, disponível 24 horas por dia, 7 dias por semana, que corrige erros e bugs para mim enquanto durmo, e quero mostrar como funciona.
[00:06.4 - 00:16.8] Este é o episódio quatro de sete da minha série “Como se tornar um desenvolvedor nativo de AI 10X”. Nos três primeiros vídeos, falei sobre a importância de criar habilidades de verificação para ensinar aos seus modelos como usar a sua aplicação.
[00:16.8 - 00:26.9] E, quando você combina essas habilidades de verificação com agentes de programação na nuvem, isso fica ainda mais poderoso, porque agora os agentes de programação na nuvem podem escrever código, verificar e validar se funciona e fazer o merge, sem
[00:26.9 - 00:28.7] você precisar participar de todo o processo.
[00:28.7 - 00:38.3] E esse é um ótimo padrão que você pode usar para criar um engenheiro de plantão que corrige erros para você de forma autônoma, para que possa se concentrar no produto, e não nas irritantes correções de erros e bugs.
[00:38.3 - 00:41.8] Primeiro, você precisa ter algum tipo de serviço que capture erros no seu app.
[00:41.8 - 00:45.1] Este vídeo não é patrocinado por ninguém, e eu uso o PostHog.
[00:45.1 - 00:54.0] Sempre que o PostHog captura um erro, ele o envia para o meu bot de correção de erros aqui, que é basicamente o ponto de partida do meu engenheiro de plantão com AI, disponível 24 horas por dia, 7 dias por semana.
[00:54.0 - 01:03.1] Ele recebe o erro e, em seguida, inicia um agente de programação na nuvem pelo Cursor. Dentro de cada agente de programação na nuvem, ele segue um processo muito preciso.
[01:03.1 - 01:08.4] Número um: verificar se consegue reproduzir o erro original por conta própria, no ambiente de computação na nuvem.
[01:08.4 - 01:18.8] Só depois que o agente de programação na nuvem consegue confirmar que o erro pode ser reproduzido no próprio ambiente local de desenvolvimento é que ele cria uma correção, verifica se ela funciona usando os dados reais de produção que usou para reproduzir
[01:18.8 - 01:25.8] o bug original e confirma se as alterações no código realmente funcionam com as habilidades de verificação que mencionei no primeiro episódio desta série.
[01:25.8 - 01:35.1] Depois que consegue confirmar que a correção funciona e resolve o erro original, ele avalia o risco de fazer o merge sem a minha participação.
[01:35.1 - 01:40.2] O princípio geral que ele segue é: se for apenas uma correção pontual e pequena de um bug, pode fazer o merge sem mim.
[01:40.2 - 01:49.5] Se for uma mudança arquitetural maior para corrigir um bug mais amplo e disseminado, ele não faz o merge por conta própria. Em vez disso, peço que solicite primeiro uma revisão minha antes de fazer o merge.
[01:49.5 - 01:53.5] E, por fim, antes de fazer o merge, outros modelos também revisam o código.
[01:53.5 - 02:03.5] Nos agentes de programação na nuvem do Cursor, uso o Grok 4.7 para implementar a solução. Depois, obrigo o código escrito pelo Grok 4.7 a passar pela revisão tanto do GPT 6.1
[02:03.5 - 02:09.3] quanto do Opus 5.5. Só quando os três modelos dizem que é seguro fazer o merge é que ele é feito automaticamente.
[02:09.3 - 02:19.4] Não me entenda mal: pagar pelas três assinaturas de AI não é barato, mas custa menos do que contratar um engenheiro em tempo integral para fazer esse trabalho para mim, especialmente agora que a startup que estou desenvolvendo, Your.be, uma startup de marketing em redes sociais com AI,
[02:19.4 - 02:20.8] já gera uma boa receita.
[02:20.8 - 02:27.1] Em vez de contratar outras pessoas, estamos tentando ao máximo ser nativos de AI e montar sistemas como este para fazer o trabalho por nós.
[02:27.1 - 02:32.5] Não é perfeito e, de vez em quando, comete alguns erros, mas engenheiros humanos de verdade também não são perfeitos e também cometem erros.
[02:32.5 - 02:42.5] Com essa configuração, bastante código acaba sendo escrito e integrado por AI. Sei que alguns de vocês estão se perguntando como mantenho a qualidade do código alta e evito que ele fique inchado. Vou explicar isso em mais detalhes no próximo vídeo
[02:42.5 - 02:43.1] desta série.

## 5 de 7

[Assistir ao Reel](https://www.instagram.com/youraveragetechbro/reel/DePGBFXtswr/)

[00:00.1 - 00:05.5] Estas são as habilidades de programação com AI que uso para entregar 30 PRs por dia, mantendo a qualidade do código alta e sem deixá-lo inchado.
[00:05.5 - 00:15.8] Este é o quinto de sete vídeos da minha série How to Become a 10X AI Native Developer. Nos quatro primeiros vídeos, falamos bastante sobre a criação de habilidades de verificação para que você possa criar agentes na nuvem que, de forma autônoma,
[00:15.8 - 00:18.6] escrevam, testem, verifiquem e integrem código para você.
[00:18.6 - 00:24.0] E a pergunta que mais me fazem é: como você mantém a qualidade do código alta quando tanto código está sendo integrado?
[00:24.0 - 00:25.9] E eu faço isso usando habilidades.
[00:25.9 - 00:32.5] Então, aqui estão algumas das habilidades de programação com AI que uso para garantir que meu código não fique inchado, seja simples, limpo e fácil de ler.
[00:32.5 - 00:37.4] A primeira habilidade — e a minha favorita — sobre a qual quero falar se chama Ponytail, e você pode conferir em ponytail.dev.
[00:37.4 - 00:41.5] E a página inicial é hilária, porque gira toda em torno deste pequeno avatar aqui.
[00:41.5 - 00:48.2] É aquele engenheiro sênior da equipe que recebe um alerta quando as coisas estão realmente ruins e quebradas, aparece, resolve tudo com, tipo, duas linhas de código e volta a dormir.
[00:48.2 - 00:58.1] E a habilidade é basicamente uma ferramenta gigantesca para desinchar o código, que aponta padrões de design ruins, simplifica tudo o máximo possível e refatora o código em módulos reutilizáveis.
[00:58.1 - 01:01.0] É muito boa e realmente ajuda a manter a qualidade do código bem alta.
[01:01.0 - 01:04.1] Essa é a primeira sobre a qual quero falar, mas temos mais duas que quero destacar.
[01:04.1 - 01:06.0] A próxima faz parte do PStack.
[01:06.0 - 01:16.1] Falei bastante sobre o PStack nos quatro primeiros vídeos desta série, mas, essencialmente, o PStack é um plugin, não apenas uma habilidade isolada, criado por um engenheiro da SpaceX que usa o nome Poteto no
[01:16.1 - 01:22.8] X. É um sistema gigantesco de engenharia para criar uma fábrica de software, entregar código com qualidade muito alta e entregar bastante código.
[01:22.8 - 01:32.8] É o que provavelmente alimenta 90% dos PRs que escrevo diariamente. E o próprio PStack já inclui várias habilidades ótimas para desinchar e simplificar o código, como esta
[01:32.8 - 01:37.1] habilidade no comments, TypeScript best practices e unslop.
[01:37.1 - 01:43.6] E, basicamente, sempre que uso o PStack, ele aciona essas ferramentas automaticamente. Além disso, também aciono externamente a habilidade Ponytail.
[01:43.6 - 01:53.6] E, por último, mas não menos importante, a terceira habilidade que ele também aciona é esta habilidade thermonuclear code quality review, outra habilidade criada pela equipe da Cursor/SpaceX AI.
[01:53.6 - 02:00.2] Ela faz praticamente a mesma coisa que as duas primeiras habilidades que mencionamos, a Ponytail e algumas das outras sub-habilidades que o PStack oferece.
[02:00.2 - 02:10.2] Então, basicamente, em cada PR que escrevo, reúno tudo isso em um único comando simplify, que aciona todos os comandos de simplificação da Ponytail, do PStack e
[02:10.2 - 02:17.5] da habilidade thermonuclear code quality review, para manter minhas alterações de código o mais enxutas possível e a qualidade alta.
[02:17.5 - 02:27.5] No próximo vídeo desta série, vou falar sobre como escrever prompts realmente eficazes, para que você possa confiar plenamente que seus agentes vão melhorar significativamente a qualidade do trabalho que fazem e, assim, não precise mais
[02:27.5 - 02:32.8] supervisioná-los nem gerenciá-los. Em vez disso, você poderá confiar que eles estão realmente fazendo o trabalho sozinhos, sem você precisar se envolver.

## 6 de 7

[Assistir ao Reel](https://www.instagram.com/youraveragetechbro/reel/DeerQcfxN_T/)

[00:00.1 - 00:04.3] É assim que eu uso prompts para fazer a AI implementar funcionalidades sem bugs de primeira e com alto grau de confiança.
[00:04.3 - 00:14.5] Este é o vídeo seis de sete da minha série Como se tornar um engenheiro nativo de AI 10X, e nos primeiros seis vídeos falei sobre coisas como a importância de criar habilidades de validação e verificação para não só deixar seu LLM
[00:14.5 - 00:24.5] escrever o código, mas também testar o código que você realmente escreveu usando um navegador de verdade, como orquestro agentes paralelos usando agentes na nuvem em vez de árvores de trabalho do GitHub, e algumas das minhas habilidades de programação favoritas que uso para
[00:24.5 - 00:27.4] manter a qualidade do meu código alta e evitar ao máximo código feito às pressas.
[00:27.4 - 00:36.8] E neste vídeo quero falar sobre minha estratégia de prompting para obter resultados realmente bons, relativamente sem bugs e com alto grau de confiança. No fim das contas, meu prompt tem três seções distintas.
[00:36.8 - 00:40.0] A primeira é listar a correção do bug ou a funcionalidade que estou tentando desenvolver.
[00:40.0 - 00:41.9] A segunda seção é a seção de contexto.
[00:41.9 - 00:48.0] É aqui que despejo todo e qualquer contexto que possa ser útil: todas as referências a arquivos, documentos de design, tudo.
[00:48.0 - 00:54.9] Eu dou ao agente o máximo possível de materiais de referência para garantir que ele saiba onde procurar para implementar uma determinada funcionalidade.
[00:54.9 - 01:03.4] E, por último, mas não menos importante — e talvez a parte mais importante —, crio uma lista de cenários de validação e verificação que precisam passar para determinar que a tarefa está concluída.
[01:03.4 - 01:10.6] De qualquer forma, continuo fazendo todo o trabalho de engenharia, mas agora esse trabalho fica concentrado no início, na escrita do prompt, e não em eu mesmo escrever o código.
[01:10.6 - 01:20.7] Não é incomum eu passar 15, talvez até 30 minutos escrevendo aquele prompt inicial para garantir que esteja bem claro, tenha todas as informações certas e, acima de tudo, inclua todas as verificações e todos os casos
[01:20.7 - 01:21.9] extremos que preciso considerar.
[01:21.9 - 01:32.0] É quase como se você tivesse um engenheiro júnior para quem está escrevendo um ticket, e você quisesse garantir que esse ticket tivesse o máximo de contexto detalhado possível, para que o engenheiro júnior que vai implementar de fato não cometa erros e tente escrever
[01:32.0 - 01:33.1] o código de acordo com o seu padrão.
[01:33.1 - 01:42.2] E você não precisa seguir esse processo rigoroso e intenso de escrita de prompts, porque a AI está muito inteligente hoje em dia, e tenho certeza de que, se você simplesmente der a ela um prompt bem vago, ela consegue descobrir tudo sozinha.
[01:42.2 - 01:50.5] Mas, na minha opinião, deixar todas essas decisões e a busca por contexto por conta da AI muitas vezes leva ao desperdício de tokens, e todos sabemos como os tokens estão caros hoje em dia.
[01:50.5 - 01:55.0] E, mais importante, você começa a perder o contexto do que está realmente desenvolvendo e do que já está acontecendo.
[01:55.0 - 02:04.2] E, com a AI colocando os desenvolvedores em um nível de abstração mais alto do que nunca, não sei se é necessariamente seguro ficar tão distante do código e dos detalhes da implementação.
[02:04.2 - 02:14.2] E isso me lembra um tuíte de um dos criadores do Claude Code, que disse: “O que mais temo é a gente acabar com os ganhos de produtividade dos agentes simplesmente ficando mais preguiçosos.” Então, faça o possível para não ser preguiçoso
[02:14.2 - 02:21.9] com os prompts, porque prompts preguiçosos podem funcionar, mas é mais eficaz e produtivo ser muito preciso sobre o que você está pedindo ao agente para fazer, usando um prompt bem detalhado.
[02:21.9 - 02:23.3] E não me entenda mal, não sou perfeito.
[02:23.3 - 02:24.3] Não faço isso o tempo todo.
[02:24.3 - 02:34.2] Às vezes, passo tarefas meio vagas para a AI, e às vezes funciona, mas já aconteceu várias vezes de isso me ferrar e acabar me obrigando a reescrever o sistema inteiro para eu realmente entender o que está acontecendo.

## 7 de 7

[Assistir ao Reel](https://www.instagram.com/youraveragetechbro/reel/DesEIfyTofn/)

[00:00.1 - 00:04.2] Esta é minha stack atual de programação com AI, que me ajuda a entregar mais de trinta PRs em um único dia.
[00:04.2 - 00:08.9] Este é o vídeo sete de sete da minha série Como se tornar um engenheiro AI Native 10X.
[00:08.9 - 00:19.4] E, nos vídeos anteriores, falamos sobre criar habilidades de verificação e sobre como esse provavelmente é o maior investimento que você pode fazer na sua stack de programação com AI, e sobre como aproveito as habilidades de verificação e os agentes de programação na nuvem para criar engenheiros de software de plantão 24 horas por dia, sete dias por semana
[00:19.4 - 00:22.4] que corrigem bugs para mim enquanto durmo.
[00:22.4 - 00:30.1] E, para o vídeo final desta série, quis mostrar qual é a minha stack atual de programação com AI na data em que estou gravando, que é 19 de outubro de 2026.
[00:30.1 - 00:40.3] Quero ser bem específico sobre a data em que estou gravando este vídeo porque o setor de AI muda muito rápido, e até mesmo do início desta série até o fim, com este vídeo final, minha stack de programação mudou
[00:40.3 - 00:41.0] muito.
[00:41.0 - 00:45.9] Para começar, ainda uso bastante o GroqBot, tanto para coisas pessoais quanto para o trabalho.
[00:45.9 - 00:53.4] Uso principalmente o GroqBot com os agentes de programação na nuvem do Cursor como meu engenheiro de plantão 24 horas por dia, sete dias por semana, sobre o qual falei antes nesta série de vídeos.
[00:53.4 - 01:03.4] Basicamente, sempre que alguém usa meu app, Yorbi, que é uma ferramenta de marketing de redes sociais com AI, quando ocorre um erro, ele é enviado automaticamente para o meu GroqBot Yorbi Error Fix aqui, e
[01:03.4 - 01:13.5] ele reproduz o erro exato no próprio ambiente de computador sandbox, corrige usando os dados reais que causaram o erro original, verifica se está tudo corrigido com capturas de tela, gravações de vídeo, testes unitários, testes de ponta a ponta,
[01:13.5 - 01:18.0] o que você quiser, e depois vai lá e faz o merge para mim, se for uma alteração de risco relativamente baixo.
[01:18.0 - 01:24.9] Então, uso o GroqBot com os agentes na nuvem do Cursor principalmente como meu engenheiro de plantão, que corrige qualquer bug para mim, para que eu possa me concentrar no trabalho das funcionalidades principais.
[01:24.9 - 01:29.7] E, quanto ao que uso para meu trabalho principal com funcionalidades, no momento estou usando bastante o Opus 5.5.
[01:29.7 - 01:33.4] Tem rolado muito entusiasmo em torno desse modelo, dizendo que ele é tão bom, que é uma AGI de verdade.
[01:33.4 - 01:33.8] Será?
[01:33.8 - 01:34.8] Quer dizer, ele é bom.
[01:34.8 - 01:39.7] Consigo mesmo notar a diferença entre GPT-6.1, Opus 5.5 e Groq 4.7?
[01:39.7 - 01:47.8] Não muito, mas tanta gente exalta o Opus 5.5 que fico mais inclinado a confiar nele para lidar com tarefas maiores e mais ambiciosas.
[01:47.8 - 01:53.2] Mas posso confirmar que, com o Claude Opus 5.5, você tem muito mais usos do que com qualquer modelo GPT ou Groq.
[01:53.2 - 01:53.9] É meio absurdo.
[01:53.9 - 01:58.6] Nunca nem cheguei perto de ficar sem usos com o Opus 5.5, o que não acontecia há alguns meses.
[01:58.6 - 02:08.6] E, embora eu o use principalmente no app Claude para desktop, tenho experimentado o T3 Code, que é uma espécie de estrutura agêntica de código aberto para a sua estrutura, que permite usar vários modelos diferentes,
[02:08.6 - 02:14.4] porque tenho uma assinatura de cada um dos quatro grandes provedores: Google, Groq, Claude e OpenAI, e ele é muito bom.
[02:14.4 - 02:20.4] Provavelmente vou fazer uma análise completa do T3 Code mais para frente e, se tiver interesse em ver isso, não deixe de me seguir.
[02:20.4 - 02:26.1] Mas essa é minha configuração de programação: GroqBot com agentes na nuvem e, no dia a dia, o Opus 5.5 fazendo tudo funcionar.
[02:26.1 - 02:27.6] Espero que tenham gostado desta pequena série de vídeos.
[02:27.6 - 02:31.0] Se tiverem mais alguma coisa sobre a qual queiram que eu fale e faça vídeos, me contem nos comentários aqui embaixo.
