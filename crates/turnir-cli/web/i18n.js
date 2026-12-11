// Traduceri pentru paginile TURNIR: jucător, manetă, scanare, arbitru, overlay-uri și meniul jocului.
// Textele paginilor rămân scrise în română; acest script le înlocuiește pe loc.
// Ce nu este în tabel rămâne în română (de exemplu mesajele de eroare ale serverului).
(function () {
  "use strict";
  const LANGS = { ro: "Română", en: "English", hu: "Magyar" };
  const D = {
    "Pauză": ["Pause", "Szünet"],
    "Continuă": ["Resume", "Folytatás"],
    "Crainic (comentariu vorbit al meciului)": ["Announcer (spoken match commentary)", "Kommentátor (felolvasott mérkőzéskommentár)"],
    "Tactil (pericolul și loviturile se simt prin vibrații)": ["Haptic (danger and hits are felt as vibrations)", "Tapintható (a veszély és a találatok rezgésként érezhetők)"],
    "Adversarul lipsește": ["Your opponent is absent", "Az ellenfeled hiányzik"],
    "Meciuri deschise": ["Open matches", "Nyitott mérkőzések"],
    "Numele tău": ["Your name", "A neved"],
    "Depune pronosticul": ["Submit prediction", "Tipp leadása"],
    "Clasamentul pronosticurilor": ["Prediction leaderboard", "Tippverseny állása"],
    "Scor Brier": ["Brier score", "Brier-pontszám"],
    "Apare după primul meci încheiat.": ["Appears after the first finished match.", "Az első befejezett mérkőzés után jelenik meg."],
    "Niciun meci deschis acum.": ["No open match right now.", "Jelenleg nincs nyitott mérkőzés."],
    "Cât de sigur ești: ": ["How sure are you: ", "Mennyire vagy biztos: "],
    "Șanse de titlu": ["Title odds", "Bajnoki esélyek"],
    "Tragere la sorți": ["Draw", "Sorsolás"],
    "Închide depunerile": ["Close submissions", "Leadás lezárása"],
    "Aplică tragerea": ["Apply the draw", "Sorsolás alkalmazása"],
    "Aplică fără cei care lipsesc": ["Apply without the missing ones", "Alkalmazás a hiányzók nélkül"],
    "Anulează licitația": ["Cancel the auction", "Licit törlése"],
    "Arată meciul care contează cel mai mult": ["Show the match that matters most", "A legfontosabb mérkőzés mutatása"],
    "Nu cedez nimic": ["I give up nothing", "Nem adok le semmit"],
    "Cedez o viață": ["I give up one life", "Egy életet leadok"],
    "Cedez două vieți": ["I give up two lives", "Két életet leadok"],
    "Propune o licitație de handicap pentru acest meci": ["Propose a handicap auction for this match", "Hendikeplicit javaslata erre a mérkőzésre"],
    "Adversarul lipsește: joacă meciul contra fantomei lui": ["Your opponent is absent: play the match against their ghost", "Az ellenfeled hiányzik: játssz a szelleme ellen"],
    "Estimare din continuări simulate ale turneului, după ratingurile de până acum; nu este o certitudine.": ["An estimate from simulated continuations of the tournament, based on ratings so far; not a certainty.", "Becslés a torna szimulált folytatásaiból, az eddigi értékszámok alapján; nem bizonyosság."],
    "Codul tău personal": ["Your personal code", "Személyes kódod"],
    "Intră": ["Enter", "Belépés"],
    "Cod necunoscut. Verifică-l cu arbitrul.": ["Unknown code. Check it with the referee.", "Ismeretlen kód. Ellenőrizd a bíróval."],
    "Completează ambele scoruri.": ["Fill in both scores.", "Töltsd ki mindkét eredményt."],
    "De jucat": ["To play", "Lejátszandó"],
    "Jucate": ["Played", "Lejátszott"],
    "Juriu": ["Jury", "Zsűri"],
    "Turneul nu a început încă.": ["The tournament has not started yet.", "A torna még nem kezdődött el."],
    "Turneul s-a încheiat.": ["The tournament is over.", "A torna véget ért."],
    "Niciun meci deocamdată. Pagina se actualizează singură.": ["No match yet. This page updates by itself.", "Még nincs mérkőzés. Az oldal magától frissül."],
    "Trimite din nou": ["Send again", "Küldés újra"],
    "Raportează scorul": ["Report score", "Eredmény jelentése"],
    "Resimulează pe telefonul tău și atestă rezultatul": ["Re-simulate on your phone and attest the result", "Szimuláld újra a telefonodon, és igazold az eredményt"],
    "în așteptare": ["pending", "függőben"],
    "raportat de o parte": ["reported by one side", "egy fél jelentette"],
    "DISPUTĂ": ["DISPUTE", "VITA"],
    "confirmat": ["confirmed", "megerősítve"],
    "liber": ["bye", "szabad"],
    "nu se joacă": ["not played", "nem kerül lejátszásra"],
    "Finală": ["Final", "Döntő"],
    "Semifinale": ["Semifinals", "Elődöntők"],
    "Sferturi": ["Quarterfinals", "Negyeddöntők"],
    "Finala mare": ["Grand final", "Nagydöntő"],
    "Finala mare — meci decisiv": ["Grand final — decider", "Nagydöntő — döntő mérkőzés"],
    "Finala mică (locul 3)": ["Third-place match", "Bronzmérkőzés"],
    "Eliminare simplă": ["Single elimination", "Egyenes kiesés"],
    "Eliminare dublă": ["Double elimination", "Dupla kiesés"],
    "Grupă (fiecare cu fiecare)": ["Round robin", "Körmérkőzés"],
    "Sistem elvețian": ["Swiss system", "Svájci rendszer"],
    "Grupe + eliminatorii": ["Groups + play-offs", "Csoportkör + kieséses szakasz"],
    " — replay-ul se trimite singur la turneu. Pe ecranul mare: ": [" — the replay is sent to the tournament automatically. On the big screen: ", " — a visszajátszás magától elküldődik a tornának. A nagy képernyőn: "],
    "Manetă": ["Controller", "Kontroller"],
    "manșa ta este depusă": ["your leg is submitted", "a meneted be van adva"],
    "poți juca manșa": ["you can play your leg", "lejátszhatod a meneted"],
    "aștepți banda adversarului": ["waiting for your opponent's tape", "az ellenfél szalagjára vársz"],
    "înregistrează-ți banda": ["record your tape", "vedd fel a szalagod"],
    "Se încarcă…": ["Loading…", "Betöltés…"],
    "Eschivă": ["Dash", "Kitérés"],
    "Foc": ["Fire", "Tűz"],
    "Conectat. Joci!": ["Connected. You're playing!", "Csatlakozva. Játszol!"],
    "Deconectat.": ["Disconnected.", "Kapcsolat bontva."],
    "mă conectez…": ["connecting…", "csatlakozás…"],
    "Aștept să-ți vină rândul pe ecranul mare…": ["Waiting for your turn on the big screen…", "Várakozás, amíg sorra kerülsz a nagy képernyőn…"],
    "Replay din cod QR": ["Replay from QR code", "Visszajátszás QR-kódból"],
    "Se citește codul…": ["Reading the code…", "Kód olvasása…"],
    "Pentru a trimite replay-ul la turneu, introdu codul tău personal de participant.": ["To send the replay to the tournament, enter your personal participant code.", "A visszajátszás elküldéséhez add meg a személyes résztvevői kódodat."],
    "Trimite": ["Send", "Küldés"],
    "Rezultatul nu se ia din cod: serverul turneului resimulează meciul din intrările înregistrate.": ["The result is not taken from the code: the tournament server re-simulates the match from the recorded inputs.", "Az eredmény nem a kódból származik: a torna szervere újraszimulálja a mérkőzést a rögzített bemenetekből."],
    "Replay complet. Mai e nevoie de codul tău.": ["Replay complete. Your code is still needed.", "A visszajátszás teljes. Még szükség van a kódodra."],
    "Trimit replay-ul la turneu…": ["Sending the replay to the tournament…", "Visszajátszás küldése a tornának…"],
    "Replay primit și resimulat de turneu. Scorul meciului a fost înregistrat.": ["Replay received and re-simulated by the tournament. The match score has been recorded.", "A torna megkapta és újraszimulálta a visszajátszást. A mérkőzés eredménye rögzítve."],
    "Acesta nu este un cod de replay DUEL.": ["This is not a DUEL replay code.", "Ez nem DUEL visszajátszáskód."],
    "Cod invalid.": ["Invalid code.", "Érvénytelen kód."],
    "Scanează cu camera": ["Scan with the camera", "Beolvasás kamerával"],
    "Oprește camera": ["Stop the camera", "Kamera leállítása"],
    "Îndreaptă camera spre codul QR de pe ecranul de joc și ține telefonul drept.": ["Point the camera at the QR code on the game screen and hold the phone straight.", "Irányítsd a kamerát a játék képernyőjén lévő QR-kódra, és tartsd egyenesen a telefont."],
    "Camera nu este disponibilă în acest browser.": ["The camera is not available in this browser.", "A kamera nem érhető el ebben a böngészőben."],
    "Deschide această pagină scanând codul QR de după meci sau folosește camera de mai jos.": ["Open this page by scanning the QR code shown after the match, or use the camera below.", "Nyisd meg ezt az oldalt a mérkőzés utáni QR-kód beolvasásával, vagy használd a lenti kamerát."],
    "Jurnalul este semnat de organizator.": ["The log is signed by the organiser.", "A naplót a szervező aláírta."],
    // ---------- overlay-uri ----------
    "Clasament": ["Standings", "Tabella"],
    "Loc": ["Place", "Hely"],
    "Meci": ["Match", "Mérkőzés"],
    "Niciun meci programat.": ["No match scheduled.", "Nincs kiírt mérkőzés."],
    "Ora": ["Time", "Időpont"],
    "Participant": ["Participant", "Résztvevő"],
    "Program": ["Schedule", "Menetrend"],
    "Rezultate": ["Results", "Eredmények"],
    "Stație": ["Station", "Állomás"],
    "În direct": ["Live", "Élő"],
    "Momentul meciului": ["Moment of the match", "A mérkőzés pillanata"],
    "meci fără momente deosebite": ["a match without notable moments", "mérkőzés különösebb pillanatok nélkül"],
    "eschivă prin proiectil": ["dash through a projectile", "kitérés a lövedéken át"],
    "revenire de la un punct de viață": ["comeback from one hit point", "visszatérés egy életpontról"],
    "rundă perfectă": ["perfect round", "tökéletes kör"],
    "rundă fulger": ["lightning round", "villámkör"],
    "lovitură în ultimele secunde": ["hit in the final seconds", "találat az utolsó másodpercekben"],
    "runda decisivă": ["deciding round", "döntő kör"],
    // ---------- pagina arbitrului ----------
    "Ești în mod doar-citire. Deschide linkul de arbitru afișat în terminal la pornirea serverului pentru a modifica turneul.": ["You are in read-only mode. Open the referee link shown in the terminal when the server started to change the tournament.", "Csak olvasható módban vagy. A torna módosításához nyisd meg a szerver indításakor a terminálban megjelenő bírói hivatkozást."],
    "Meciuri": ["Matches", "Mérkőzések"],
    "Participanți": ["Participants", "Résztvevők"],
    "Regie": ["Broadcast", "Közvetítés"],
    "Jurnal": ["Log", "Napló"],
    "Adaugă": ["Add", "Hozzáadás"],
    "Afișează scorul în direct": ["Show live score", "Élő eredmény megjelenítése"],
    "Alege automat următorul meci": ["Pick the next match automatically", "Következő mérkőzés automatikus kiválasztása"],
    "Alege ora de început.": ["Choose the start time.", "Válaszd ki a kezdési időpontot."],
    "Alegere automată.": ["Automatic choice.", "Automatikus választás."],
    "Arhivă": ["Archive", "Archívum"],
    "Bandă cu rezultate": ["Results ticker", "Eredménycsík"],
    "Cap de serie": ["Seed", "Kiemelés"],
    "Serie": ["Seed", "Kiemelés"],
    "Cod personal": ["Personal code", "Személyes kód"],
    "Deschide adresa și salvează pagina la finalul turneului: conține tabloul, jocul, replay-urile și jurnalul.": ["Open the address and save the page at the end of the tournament: it contains the bracket, the game, the replays and the log.", "Nyisd meg a címet, és mentsd el az oldalt a torna végén: benne van az ágrajz, a játék, a visszajátszások és a napló."],
    "Eliminatorii": ["Play-offs", "Kieséses szakasz"],
    "Etapă generată.": ["Stage generated.", "Szakasz létrehozva."],
    "Jucători, separați prin virgulă": ["Players, separated by commas", "Játékosok, vesszővel elválasztva"],
    "Jurnal de arbitraj": ["Referee log", "Bírói napló"],
    "Loturi": ["Rosters", "Keretek"],
    "Meci redeschis.": ["Match reopened.", "Mérkőzés újranyitva."],
    "Meci trimis în direct.": ["Match sent live.", "Mérkőzés élő adásba küldve."],
    "Meciul din transmisie": ["Broadcast match", "A közvetített mérkőzés"],
    "Meciuri programate.": ["Matches scheduled.", "Mérkőzések beütemezve."],
    "Minute pe meci": ["Minutes per match", "Perc mérkőzésenként"],
    "Stații": ["Stations", "Állomások"],
    "Pauză între etape (min)": ["Break between stages (min)", "Szünet a szakaszok között (perc)"],
    "Nu pot contacta serverul.": ["Cannot reach the server.", "A szerver nem érhető el."],
    "Nume": ["Name", "Név"],
    "Nume participant": ["Participant name", "Résztvevő neve"],
    "Nume participant sau echipă": ["Participant or team name", "Résztvevő vagy csapat neve"],
    "Pornește turneul": ["Start the tournament", "Torna indítása"],
    "Program salvat.": ["Schedule saved.", "Menetrend mentve."],
    "Programare automată": ["Automatic scheduling", "Automatikus ütemezés"],
    "Programează meciurile nejucate": ["Schedule the unplayed matches", "A le nem játszott mérkőzések ütemezése"],
    "Programul se face după pornirea turneului.": ["The schedule is made after the tournament starts.", "A menetrend a torna indítása után készül."],
    "Meciurile se așază etapă cu etapă; niciunul nu ajunge înaintea meciurilor din care îi vin adversarii. Orele sunt în ora locală a organizatorului.": ["Matches are placed stage by stage; none comes before the matches its opponents come from. Times are in the organiser's local time.", "A mérkőzések szakaszonként kerülnek sorra; egyik sem előzi meg azokat, amelyekből az ellenfelei érkeznek. Az időpontok a szervező helyi ideje szerint értendők."],
    "Redeschide": ["Reopen", "Újranyitás"],
    "Salvează": ["Save", "Mentés"],
    "Scor recalculat din replay": ["Score recomputed from the replay", "Eredmény a visszajátszásból újraszámolva"],
    "Scor stabilit.": ["Score set.", "Eredmény rögzítve."],
    "Scor în direct actualizat.": ["Live score updated.", "Élő eredmény frissítve."],
    "Spectator pentru meciul din transmisie": ["Spectator view of the broadcast match", "Nézői nézet a közvetített mérkőzéshez"],
    "Stabilește scorul": ["Set the score", "Eredmény rögzítése"],
    "Surse de browser pentru OBS": ["Browser sources for OBS", "Böngészőforrások OBS-hez"],
    "Tabelă de scor": ["Scoreboard", "Eredményjelző"],
    "Tablou": ["Bracket", "Ágrajz"],
    "Turneul a început.": ["The tournament has started.", "A torna elkezdődött."],
    "Turneul-fișier": ["Tournament file", "Tornafájl"],
    "Început": ["Start", "Kezdés"],
    "Înscriere": ["Registration", "Nevezés"],
    "în joc": ["still in", "versenyben"],
    "Momentul meciului (DUEL)": ["Moment of the match (DUEL)", "A mérkőzés pillanata (DUEL)"],
    "Generează eliminatoriile (sau barajele, la egalitate perfectă)": ["Generate the play-offs (or tie-break matches, on a perfect tie)", "Kieséses szakasz létrehozása (vagy rájátszás tökéletes holtverseny esetén)"],
    // ---------- meniul jocului DUEL ----------
    "Părăsește meciul": ["Leave the match", "Mérkőzés elhagyása"],
    "Descarcă replay (.tdr)": ["Download replay (.tdr)", "Visszajátszás letöltése (.tdr)"],
    "Arată codul QR": ["Show the QR code", "QR-kód megjelenítése"],
    "Momente-cheie": ["Key moments", "Kulcspillanatok"],
    "Înapoi la meniu": ["Back to menu", "Vissza a menübe"],
    "Închide": ["Close", "Bezárás"],
    "Duelul cu umbra": ["Shadow duel", "Árnyékpárbaj"],
    "Actualizează": ["Refresh", "Frissítés"],
    "Înregistrezi o bandă contra botului, pe o hartă impusă. Apoi joci o singură manșă contra benzii adversarului, care își repetă mișcările în oglindă; el face același lucru contra benzii tale. Scorul meciului este suma rundelor din cele două manșe.": ["You record a tape against the bot, on a set map. Then you play a single leg against your opponent's tape, which repeats its moves mirrored; they do the same against yours. The match score is the sum of the rounds from the two legs.", "Felveszel egy szalagot a bot ellen, előre megadott pályán. Ezután egyetlen menetet játszol az ellenfeled szalagja ellen, amely tükrözve megismétli a mozdulatait; ő ugyanezt teszi a te szalagod ellen. A mérkőzés eredménye a két menet köreinek összege."],
    "Jucător A": ["Player A", "A játékos"],
    "Jucător B": ["Player B", "B játékos"],
    "o rundă": ["one round", "egy kör"],
    "Handicap": ["Handicap", "Hendikep"],
    "fără": ["none", "nincs"],
    "Draft de reguli (învinsul rundei alege o mutație cu o direcție, în pauză)": ["Rule draft (the round's loser picks a mutation with a direction key, during the break)", "Szabályválasztás (a kör vesztese a szünetben egy iránygombbal mutációt választ)"],
    "proiectile rapide": ["fast projectiles", "gyors lövedékek"],
    "eschivă rapidă": ["quick dash", "gyors kitérés"],
    "arenă schimbată": ["changed arena", "megváltozott aréna"],
    "foc rapid": ["rapid fire", "gyorstüzelés"],
    "Sunet (adversarul și proiectilele se aud în stereo)": ["Sound (the opponent and projectiles are heard in stereo)", "Hang (az ellenfél és a lövedékek sztereóban hallhatók)"],
    "La orb (fără imagine, doar după auz)": ["Blind (no picture, by ear only)", "Vakon (kép nélkül, csak hallás után)"],
    "Pe acest dispozitiv": ["On this device", "Ezen az eszközön"],
    "Contra botului": ["Against the bot", "A bot ellen"],
    "Doi jucători, o tastatură": ["Two players, one keyboard", "Két játékos, egy billentyűzet"],
    "Bot contra bot": ["Bot against bot", "Bot a bot ellen"],
    "Deschide un replay…": ["Open a replay…", "Visszajátszás megnyitása…"],
    "Contra unei fantome…": ["Against a ghost…", "Egy szellem ellen…"],
    "Scrie-ți propriul bot": ["Write your own bot", "Írd meg a saját botodat"],
    "Joacă contra botului meu": ["Play against my bot", "Játssz a botom ellen"],
    "Botul meu contra botului standard": ["My bot against the standard bot", "A botom a szabványos bot ellen"],
    "Joacă contra unui bot .wasm…": ["Play against a .wasm bot…", "Játssz egy .wasm bot ellen…"],
    "Bot .wasm contra botului standard…": [".wasm bot against the standard bot…", ".wasm bot a szabványos bot ellen…"],
    "Un bot WebAssembly poate fi scris în orice limbaj. Rulează izolat: fără acces la pagină, la rețea sau la fișiere, cu memorie limitată, și este oprit dacă nu răspunde. Vede starea cu un cadru întârziere.": ["A WebAssembly bot can be written in any language. It runs isolated: no access to the page, the network or files, with limited memory, and it is stopped if it does not answer. It sees the state one frame late.", "WebAssembly botot bármilyen nyelven lehet írni. Elszigetelten fut: nem fér hozzá az oldalhoz, a hálózathoz vagy a fájlokhoz, korlátozott a memóriája, és leáll, ha nem válaszol. Az állapotot egy képkocka késéssel látja."],
    "În rețea": ["Over the network", "Hálózaton"],
    "Găzduiește un meci": ["Host a match", "Mérkőzés indítása házigazdaként"],
    "Codul gazdei": ["Host's code", "A házigazda kódja"],
    "Lasă botul să joace în locul meu (test de conexiune)": ["Let the bot play for me (connection test)", "Játsszon helyettem a bot (kapcsolatteszt)"],
    "Gazda este jucătorul A și alege regulile. Sămânța meciului se stabilește prin angajament dublu, deci niciuna dintre părți nu o poate alege. Legătura este directă între cele două browsere (WebRTC); dacă nu se poate, meciul trece prin serverul turneului. Ține fila în prim-plan pe durata meciului.": ["The host is player A and chooses the rules. The match seed is set by a two-sided commitment, so neither side can choose it. The connection is direct between the two browsers (WebRTC); if that is not possible, the match goes through the tournament server. Keep the tab in the foreground during the match.", "A házigazda az A játékos, és ő választja a szabályokat. A mérkőzés kezdőértékét kétoldalú elköteleződés rögzíti, így egyik fél sem választhatja meg. A kapcsolat közvetlen a két böngésző között (WebRTC); ha ez nem lehetséges, a mérkőzés a torna szerverén keresztül megy. A mérkőzés alatt tartsd előtérben a lapot."],
    "Comenzi": ["Controls", "Irányítás"],
    "Codul meciului:": ["Match code:", "A mérkőzés kódja:"],
    "Spune-i adversarului codul. Aștept să intre…": ["Tell your opponent the code. Waiting for them to join…", "Mondd meg a kódot az ellenfelednek. Várakozás a csatlakozására…"],
    "Renunță": ["Cancel", "Mégse"],
    "Legătură prin serverul turneului (releu).": ["Connected through the tournament server (relay).", "Kapcsolat a torna szerverén keresztül (relé)."],
  };
  // Texte cu părți variabile: [expresie, engleză, maghiară]; $1… sunt grupurile, T(…) traduce un grup.
  const R = [
    [/^Runda (\d+)$/, "Round $1", "$1. forduló"],
    [/^Grupa (\w+) — Runda (\d+)$/, "Group $1 — Round $2", "$1 csoport — $2. forduló"],
    [/^Grupa (\w+) — Baraj$/, "Group $1 — Play-off", "$1 csoport — Rájátszás"],
    [/^Tablou principal — (.+)$/, "Winners bracket — T($1)", "Felső ág — T($1)"],
    [/^Tablou secundar — Runda (\d+)$/, "Losers bracket — Round $1", "Alsó ág — $1. forduló"],
    [/^Salut, (.+)$/, "Hello, $1", "Szia, $1"],
    [/^(.*) \(tu\)$/, "$1 (you)", "$1 (te)"],
    [/^Rapoartele diferă: tu (.+), adversarul (.+)\. Corectează raportul sau cheamă arbitrul\.$/, "The reports differ: you $1, your opponent $2. Correct your report or call the referee.", "A jelentések eltérnek: te $1, az ellenfeled $2. Javítsd ki a jelentésed, vagy hívd a bírót."],
    [/^Ai raportat (.+)\. Se așteaptă confirmarea adversarului\.$/, "You reported $1. Waiting for your opponent to confirm.", "$1 eredményt jelentettél. Az ellenfél megerősítésére várunk."],
    [/^Adversarul a raportat (.+)\. Introdu același scor pentru a confirma\.$/, "Your opponent reported $1. Enter the same score to confirm.", "Az ellenfeled $1 eredményt jelentett. A megerősítéshez írd be ugyanazt."],
    [/^Confirmă (.+)$/, "Confirm $1", "$1 megerősítése"],
    [/^(\d+) din (\d+) atestări$/, "$1 of $2 attestations", "$1 / $2 igazolás"],
    [/^Scorul se scrie în dreptul fiecărui nume \(cel mai bun din (\d+)\)\.$/, "Write the score next to each name (best of $1).", "Az eredményt a nevek mellé írd ($1 játszmából a jobb)."],
    [/^Scorul se scrie în dreptul fiecărui nume\.$/, "Write the score next to each name.", "Az eredményt a nevek mellé írd."],
    [/^Joacă meciul M(\d+) în DUEL$/, "Play match M$1 in DUEL", "Játszd le az M$1 mérkőzést a DUEL-ben"],
    [/^Duelul cu umbra, M(\d+)$/, "Shadow duel, M$1", "Árnyékpárbaj, M$1"],
    [/^ — (.+)\. Nu trebuie să fiți conectați în același timp\.$/, " — T($1). You do not need to be online at the same time.", " — T($1). Nem kell egyszerre online lennetek."],
    [/^ATENȚIE: jurnalul turneului a fost rescris față de ce a văzut acest telefon \(intrarea (\d+)\)\. Anunță arbitrul și ceilalți participanți\.$/, "WARNING: the tournament log has been rewritten compared with what this phone saw (entry $1). Tell the referee and the other participants.", "FIGYELEM: a torna naplóját átírták ahhoz képest, amit ez a telefon látott ($1. bejegyzés). Szólj a bírónak és a többi résztvevőnek."],
    [/^ATENȚIE: cheia cu care organizatorul semnează jurnalul s-a schimbat față de cea văzută de acest telefon\. Anunță arbitrul și ceilalți participanți\.$/, "WARNING: the key the organiser signs the log with has changed from the one this phone saw. Tell the referee and the other participants.", "FIGYELEM: megváltozott a kulcs, amellyel a szervező a naplót aláírja, ahhoz képest, amit ez a telefon látott. Szólj a bírónak és a többi résztvevőnek."],
    [/^Ești (A|B)$/, "You are $1", "Te vagy: $1"],
    [/^Meciul M(\d+)$/, "Match M$1", "M$1 mérkőzés"],
    [/^Am (\d+) din (\d+) coduri\. Scanează-le și pe celelalte: (.+)\.$/, "I have $1 of $2 codes. Scan the others too: $3.", "$1 / $2 kód megvan. Olvasd be a többit is: $3."],
    [/^Scor (.+)$/, "Score $1", "$1 eredménye"],
    [/^minutul (\S+)$/, "minute $1", "$1. perc"],
    [/^precizie (.+)$/, "accuracy $1", "pontosság $1"],
    [/^eschive (.+)$/, "dashes $1", "kitérések $1"],
    [/^Nepotriviri în program \((\d+)\)$/, "Schedule conflicts ($1)", "Ütközések a menetrendben ($1)"],
    [/^Participanți \((\d+)\)$/, "Participants ($1)", "Résztvevők ($1)"],
    [/^Generează runda (\d+) din (\d+)$/, "Generate round $1 of $2", "$1. forduló létrehozása ($2-ből)"],
    [/^Viteză ×(\d+)$/, "Speed ×$1", "Sebesség ×$1"],
    [/^Joacă contra benzii lui (.+)$/, "Play against $1's tape", "Játssz $1 szalagja ellen"],
    [/^Fantoma lui (.+) \(\.ghost\)$/, "$1's ghost (.ghost)", "$1 szelleme (.ghost)"],
    [/^Fantoma neurală a lui (.+)$/, "$1's neural ghost", "$1 neurális szelleme"],
    [/^cel mai bun din (\d+)$/, "best of $1", "$1 körből a jobb"],
    [/^(A|B) pornește cu (\d) vieți$/, "$1 starts with $2 lives", "$1 $2 élettel indul"],
    [/^(A|B) pornește cu 1 viață$/, "$1 starts with 1 life", "$1 1 élettel indul"],
  ];
  let lang = "ro";
  try { lang = new URLSearchParams(location.search).get("lang") || localStorage.getItem("turnir-lang") || (navigator.language || "ro").slice(0, 2); } catch (e) {}
  if (!LANGS[lang]) lang = "ro";
  const idx = () => (lang === "en" ? 0 : 1);
  function one(s) {
    if (lang === "ro" || !s) return s;
    const lead = s.match(/^\s*/)[0], tail = s.match(/\s*$/)[0];
    const hit = D[s] || D[s.trim()];
    if (hit) return D[s] ? hit[idx()] : lead + hit[idx()] + tail;
    for (const [re, en, hu] of R) {
      const m = s.match(re);
      if (m) return (lang === "en" ? en : hu).replace(/T\(\$(\d)\)/g, (_, k) => one(m[Number(k)])).replace(/\$(\d)/g, (_, k) => m[Number(k)]);
    }
    return null;
  }
  // Un text poate fi alcătuit din bucăți despărțite prin „ · ”.
  function T(s) {
    if (lang === "ro") return s;
    const whole = one(s);
    if (whole != null) return whole;
    if (s.indexOf(" · ") < 0) return s;
    return s.split(" · ").map(p => { const t = one(p); return t == null ? p : t; }).join(" · ");
  }
  const src = new WeakMap();   // nodul → textul românesc din care a fost tradus
  const made = new WeakMap();  // nodul → traducerea pusă de noi
  function text(n) {
    const cur = n.nodeValue;
    if (made.get(n) !== cur) src.set(n, cur);       // pagina a scris un text nou
    const t = T(src.get(n));
    made.set(n, t);
    if (t !== cur) n.nodeValue = t;
  }
  function attrs(e) {
    for (const a of ["aria-label", "placeholder", "title"]) {
      if (!e.hasAttribute || !e.hasAttribute(a)) continue;
      const key = "i18n" + a.replace("-", ""), cur = e.getAttribute(a);
      if (e.dataset[key + "t"] !== cur) e.dataset[key] = cur;
      const t = T(e.dataset[key]);
      e.dataset[key + "t"] = t;
      if (t !== cur) e.setAttribute(a, t);
    }
  }
  function walk(root) {
    if (root.nodeType === 3) { text(root); return; }
    if (root.nodeType !== 1 || root.tagName === "SCRIPT" || root.tagName === "STYLE" || root.id === "i18n-pick") return;
    attrs(root);
    for (const c of root.childNodes) walk(c);
  }
  function start() {
    document.documentElement.lang = lang;
    const pick = document.createElement("select");
    pick.id = "i18n-pick"; pick.setAttribute("aria-label", "Limba / Language / Nyelv");
    pick.style.cssText = "position:fixed;top:.4rem;right:.4rem;font:inherit;font-size:.8rem;padding:.2rem;z-index:9";
    for (const k in LANGS) { const o = document.createElement("option"); o.value = k; o.textContent = LANGS[k]; o.selected = k === lang; pick.append(o); }
    pick.onchange = () => { lang = pick.value; try { localStorage.setItem("turnir-lang", lang); } catch (e) {} document.documentElement.lang = lang; walk(document.body); };
    // Pe overlay-uri lista nu apare în imagine: limba se alege cu ?lang=.
    if (location.pathname !== "/overlay") document.body.append(pick);
    walk(document.body);
    new MutationObserver(list => { for (const m of list) { if (m.type === "characterData") text(m.target); else if (m.type === "attributes") attrs(m.target); else for (const n of m.addedNodes) walk(n); } })
      .observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["aria-label", "placeholder", "title"] });
  }
  window.turnirI18n = { T, lang: () => lang };
  if (document.body) start(); else addEventListener("DOMContentLoaded", start);
})();
