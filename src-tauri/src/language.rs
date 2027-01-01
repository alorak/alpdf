//! Texts outside the page: menus, tray, dialogs and errors. The page decides
//! the language (web/public/language.js) and passes it on through set_language.

use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

use tauri::{AppHandle, Manager};

#[cfg(desktop)]
use crate::{menu, tray};

const LANGUAGES: [&str; 6] = ["en", "tr", "de", "es", "fr", "it"];

/// Index into LANGUAGES and into every row of TEXTS.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

#[rustfmt::skip]
const TEXTS: &[[&str; 6]] = &[
    // Menu bar
    ["About alpdf", "alpdf Hakkında", "Über alpdf", "Acerca de alpdf", "À propos d’alpdf", "Informazioni su alpdf"],
    ["About", "Hakkında", "Info", "Acerca de", "À propos", "Informazioni"],
    ["Check for Updates…", "Güncellemeleri Denetle…", "Nach Updates suchen…", "Buscar actualizaciones…", "Rechercher les mises à jour…", "Verifica aggiornamenti…"],
    ["Hide alpdf", "alpdf'i Gizle", "alpdf ausblenden", "Ocultar alpdf", "Masquer alpdf", "Nascondi alpdf"],
    ["Hide Others", "Diğerlerini Gizle", "Andere ausblenden", "Ocultar otros", "Masquer les autres", "Nascondi altre"],
    ["Show All", "Tümünü Göster", "Alle einblenden", "Mostrar todo", "Tout afficher", "Mostra tutte"],
    ["Quit alpdf", "alpdf'ten Çık", "alpdf beenden", "Salir de alpdf", "Quitter alpdf", "Esci da alpdf"],
    ["File", "Dosya", "Datei", "Archivo", "Fichier", "File"],
    ["Open PDF…", "PDF Aç…", "PDF öffnen…", "Abrir PDF…", "Ouvrir un PDF…", "Apri PDF…"],
    ["PDF and e-books", "PDF ve e-kitaplar", "PDF und E-Books", "PDF y libros electrónicos", "PDF et livres numériques", "PDF ed e-book"],
    ["Library", "Kitaplık", "Bibliothek", "Biblioteca", "Bibliothèque", "Libreria"],
    ["PDF Details…", "PDF Bilgileri…", "PDF-Informationen…", "Información del PDF…", "Informations sur le PDF…", "Informazioni sul PDF…"],
    ["Print…", "Yazdır…", "Drucken…", "Imprimir…", "Imprimer…", "Stampa…"],
    ["Where is this PDF now?", "Bu PDF şimdi nerede?", "Wo ist dieses PDF jetzt?", "¿Dónde está ahora este PDF?", "Où se trouve ce PDF maintenant ?", "Dove si trova ora questo PDF?"],
    ["Save PDF with Notes…", "Notlarla PDF Kaydet…", "PDF mit Notizen speichern…", "Guardar PDF con notas…", "Enregistrer le PDF annoté…", "Salva PDF con note…"],
    ["Back Up Everything…", "Tümünü Yedekle…", "Alles sichern…", "Hacer copia de todo…", "Tout sauvegarder…", "Esegui backup di tutto…"],
    ["Close Window", "Pencereyi Kapat", "Fenster schließen", "Cerrar ventana", "Fermer la fenêtre", "Chiudi finestra"],
    ["Quit", "Çık", "Beenden", "Salir", "Quitter", "Esci"],
    ["Edit", "Düzen", "Bearbeiten", "Edición", "Édition", "Modifica"],
    ["Undo", "Geri Al", "Widerrufen", "Deshacer", "Annuler", "Annulla"],
    ["Redo", "Yinele", "Wiederholen", "Rehacer", "Rétablir", "Ripristina"],
    ["Cut", "Kes", "Ausschneiden", "Cortar", "Couper", "Taglia"],
    ["Copy", "Kopyala", "Kopieren", "Copiar", "Copier", "Copia"],
    ["Paste", "Yapıştır", "Einsetzen", "Pegar", "Coller", "Incolla"],
    ["Select All", "Tümünü Seç", "Alles auswählen", "Seleccionar todo", "Tout sélectionner", "Seleziona tutto"],
    ["Find…", "Bul…", "Suchen…", "Buscar…", "Rechercher…", "Cerca…"],
    ["View", "Görünüm", "Darstellung", "Visualización", "Présentation", "Vista"],
    ["Zoom In", "Yakınlaştır", "Vergrößern", "Acercar", "Zoom avant", "Ingrandisci"],
    ["Zoom Out", "Uzaklaştır", "Verkleinern", "Alejar", "Zoom arrière", "Riduci"],
    ["Fit Page", "Sayfayı Sığdır", "Ganze Seite", "Ajustar página", "Page entière", "Pagina intera"],
    ["Fit Width", "Genişliğe Sığdır", "An Breite anpassen", "Ajustar al ancho", "Ajuster à la largeur", "Adatta alla larghezza"],
    ["Reload", "Yeniden Yükle", "Neu laden", "Recargar", "Recharger", "Ricarica"],
    ["Presentation Mode", "Sunum Modu", "Präsentationsmodus", "Modo presentación", "Mode présentation", "Modalità presentazione"],
    ["Full Screen", "Tam Ekran", "Vollbild", "Pantalla completa", "Plein écran", "Schermo intero"],
    ["Window", "Pencere", "Fenster", "Ventana", "Fenêtre", "Finestra"],
    ["Minimize", "Simge Durumuna Küçült", "Im Dock ablegen", "Minimizar", "Placer dans le Dock", "Contrai"],
    ["Zoom", "Büyüt", "Zoomen", "Zoom", "Réduire/agrandir", "Ridimensiona"],
    ["Show alpdf", "alpdf'i Göster", "alpdf anzeigen", "Mostrar alpdf", "Afficher alpdf", "Mostra alpdf"],
    ["Help", "Yardım", "Hilfe", "Ayuda", "Aide", "Aiuto"],
    // Tray
    ["Recently Opened PDFs", "Son Açılan PDF'ler", "Zuletzt geöffnete PDFs", "PDF abiertos recientemente", "PDF ouverts récemment", "PDF aperti di recente"],
    ["No PDF opened yet", "Henüz PDF açılmadı", "Noch keine PDF geöffnet", "Aún no se ha abierto ningún PDF", "Aucun PDF ouvert", "Nessun PDF aperto"],
    ["Recent Bookmarks", "Son Yer İmleri", "Neueste Lesezeichen", "Marcadores recientes", "Signets récents", "Segnalibri recenti"],
    ["No bookmarks yet", "Henüz yer imi yok", "Noch keine Lesezeichen", "Aún no hay marcadores", "Aucun signet", "Ancora nessun segnalibro"],
    ["Page", "Sayfa", "Seite", "Página", "Page", "Pagina"],
    // Updates
    ["Could not update", "Güncellenemedi", "Update fehlgeschlagen", "No se pudo actualizar", "Échec de la mise à jour", "Aggiornamento non riuscito"],
    ["Could not check for a new version. Check your internet connection.", "Yeni sürüm bilgisi alınamadı. İnternet bağlantını denetle.", "Es konnte nicht nach einer neuen Version gesucht werden. Prüfe deine Internetverbindung.", "No se pudo comprobar si hay una versión nueva. Revisa tu conexión a internet.", "Impossible de rechercher une nouvelle version. Vérifiez votre connexion internet.", "Impossibile verificare la presenza di una nuova versione. Controlla la connessione a internet."],
    ["The new version could not be installed; the current one keeps working.", "Yeni sürüm kurulamadı; şimdiki sürüm çalışmaya devam ediyor.", "Die neue Version konnte nicht installiert werden; die aktuelle funktioniert weiterhin.", "No se pudo instalar la versión nueva; la actual sigue funcionando.", "La nouvelle version n’a pas pu être installée ; la version actuelle continue de fonctionner.", "Impossibile installare la nuova versione; quella attuale continua a funzionare."],
    ["alpdf is up to date", "alpdf güncel", "alpdf ist aktuell", "alpdf está actualizado", "alpdf est à jour", "alpdf è aggiornato"],
    ["You have the latest version ({0}).", "En yeni sürümü kullanıyorsun ({0}).", "Du verwendest die neueste Version ({0}).", "Tienes la versión más reciente ({0}).", "Vous utilisez la dernière version ({0}).", "Stai usando la versione più recente ({0})."],
    ["There is a new version, but alpdf cannot be updated where it is now. Move alpdf to the Applications folder and open it again.", "Yeni sürüm var ama uygulama taşınmadan güncellenemiyor. alpdf'i Applications klasörüne taşıyıp yeniden aç.", "Es gibt eine neue Version, aber alpdf kann am jetzigen Ort nicht aktualisiert werden. Verschiebe alpdf in den Ordner „Programme“ und öffne es erneut.", "Hay una versión nueva, pero alpdf no se puede actualizar donde está ahora. Muévelo a la carpeta Aplicaciones y vuelve a abrirlo.", "Une nouvelle version existe, mais alpdf ne peut pas être mis à jour à son emplacement actuel. Déplacez-le dans le dossier Applications, puis rouvrez-le.", "È disponibile una nuova versione, ma alpdf non può essere aggiornato nella posizione attuale. Spostalo nella cartella Applicazioni e riaprilo."],
    ["A new version is ready", "Yeni sürüm hazır", "Eine neue Version ist verfügbar", "Hay una versión nueva", "Une nouvelle version est disponible", "È disponibile una nuova versione"],
    ["Update and Restart", "Güncelle ve Yeniden Başlat", "Aktualisieren und neu starten", "Actualizar y reiniciar", "Mettre à jour et redémarrer", "Aggiorna e riavvia"],
    ["Later", "Sonra", "Später", "Más tarde", "Plus tard", "Più tardi"],
    ["Downloading update: {0}%", "Güncelleme indiriliyor: %{0}", "Update wird geladen: {0} %", "Descargando actualización: {0} %", "Téléchargement de la mise à jour : {0} %", "Download dell'aggiornamento: {0}%"],
    ["alpdf {0} is available. You have {1}.", "alpdf {0} indirilebilir. Sende {1} var.", "alpdf {0} ist verfügbar. Du hast {1}.", "alpdf {0} está disponible. Tienes la {1}.", "alpdf {0} est disponible. Vous avez la version {1}.", "alpdf {0} è disponibile. Hai la {1}."],
    ["alpdf {0} is available. You can download it from Help → About.", "alpdf {0} çıktı. Yardım → Hakkında penceresinden indirebilirsin.", "alpdf {0} ist verfügbar. Du kannst es unter Hilfe → Info herunterladen.", "alpdf {0} está disponible. Puedes descargarlo desde Ayuda → Acerca de.", "alpdf {0} est disponible. Vous pouvez le télécharger depuis Aide → À propos.", "alpdf {0} è disponibile. Puoi scaricarlo da Aiuto → Informazioni."],
    ["Download", "İndir", "Herunterladen", "Descargar", "Télécharger", "Scarica"],
    // Files, links and printing
    ["The file is no longer available.", "Dosya artık kullanılamıyor.", "Die Datei ist nicht mehr verfügbar.", "El archivo ya no está disponible.", "Le fichier n’est plus disponible.", "Il file non è più disponibile."],
    ["The file could not be read: {0}", "Dosya okunamadı: {0}", "Die Datei konnte nicht gelesen werden: {0}", "No se pudo leer el archivo: {0}", "Le fichier n’a pas pu être lu : {0}", "Impossibile leggere il file: {0}"],
    ["Invalid save request.", "Geçersiz kayıt isteği.", "Ungültige Speicheranfrage.", "Solicitud de guardado no válida.", "Demande d’enregistrement non valide.", "Richiesta di salvataggio non valida."],
    ["Invalid data to save.", "Geçersiz kayıt verisi.", "Ungültige Daten zum Speichern.", "Datos de guardado no válidos.", "Données à enregistrer non valides.", "Dati da salvare non validi."],
    ["The file being saved was not found.", "Kayıt bulunamadı.", "Die zu speichernde Datei wurde nicht gefunden.", "No se encontró el archivo que se estaba guardando.", "Le fichier en cours d’enregistrement est introuvable.", "Il file in fase di salvataggio non è stato trovato."],
    ["The file was written incompletely; saving was cancelled.", "Dosya eksik yazıldı; kayıt iptal edildi.", "Die Datei wurde unvollständig geschrieben; das Speichern wurde abgebrochen.", "El archivo se escribió incompleto; se canceló el guardado.", "Le fichier a été écrit partiellement ; l’enregistrement a été annulé.", "Il file è stato scritto solo in parte; il salvataggio è stato annullato."],
    ["The file could not be written: {0}", "Dosya yazılamadı: {0}", "Die Datei konnte nicht geschrieben werden: {0}", "No se pudo escribir el archivo: {0}", "Le fichier n’a pas pu être écrit : {0}", "Impossibile scrivere il file: {0}"],
    ["Invalid address.", "Geçersiz adres.", "Ungültige Adresse.", "Dirección no válida.", "Adresse non valide.", "Indirizzo non valido."],
    ["Addresses of this kind are not opened.", "Bu tür adresler açılmıyor.", "Adressen dieser Art werden nicht geöffnet.", "Este tipo de direcciones no se abre.", "Ce type d’adresse n’est pas ouvert.", "Gli indirizzi di questo tipo non vengono aperti."],
    ["Invalid print data.", "Geçersiz yazdırma verisi.", "Ungültige Druckdaten.", "Datos de impresión no válidos.", "Données d’impression non valides.", "Dati di stampa non validi."],
    ["Printing is only supported on macOS.", "Yazdırma yalnızca macOS'te destekleniyor.", "Drucken wird nur unter macOS unterstützt.", "La impresión solo es compatible con macOS.", "L’impression n’est prise en charge que sur macOS.", "La stampa è supportata solo su macOS."],
    ["Printing did not start on the main thread.", "Yazdırma ana iş parçacığında başlamadı.", "Der Druck wurde nicht im Hauptthread gestartet.", "La impresión no se inició en el hilo principal.", "L’impression n’a pas démarré dans le fil principal.", "La stampa non è stata avviata nel thread principale."],
    ["The PDF could not be read for printing.", "PDF yazdırma için okunamadı.", "Die PDF konnte nicht zum Drucken gelesen werden.", "No se pudo leer el PDF para imprimirlo.", "Le PDF n’a pas pu être lu pour l’impression.", "Impossibile leggere il PDF per la stampa."],
    ["The PDF is password protected.", "PDF parola korumalı.", "Die PDF ist passwortgeschützt.", "El PDF está protegido con contraseña.", "Le PDF est protégé par mot de passe.", "Il PDF è protetto da password."],
    ["The owner of this PDF does not allow printing.", "Bu PDF'in sahibi yazdırmaya izin vermemiş.", "Der Eigentümer dieser PDF erlaubt das Drucken nicht.", "El propietario de este PDF no permite imprimirlo.", "Le propriétaire de ce PDF n’autorise pas l’impression.", "Il proprietario di questo PDF non consente la stampa."],
    ["The macOS print window could not be opened.", "macOS yazdırma penceresi açılamadı.", "Das macOS-Druckfenster konnte nicht geöffnet werden.", "No se pudo abrir la ventana de impresión de macOS.", "La fenêtre d’impression de macOS n’a pas pu être ouverte.", "Impossibile aprire la finestra di stampa di macOS."],
];

/// The English text in the current language.
pub fn t(english: &'static str) -> &'static str {
    TEXTS
        .iter()
        .find(|row| row[0] == english)
        .map_or(english, |row| row[CURRENT.load(Ordering::Relaxed)])
}

/// Like t(), with "{0}", "{1}", … replaced by the values.
pub fn fill(english: &'static str, values: &[&dyn std::fmt::Display]) -> String {
    let mut text = t(english).to_string();
    // From the last one, so that a value containing "{0}" stays as it is.
    for (index, value) in values.iter().enumerate().rev() {
        text = text.replace(&format!("{{{index}}}"), &value.to_string());
    }
    text
}

fn position(language: &str) -> Option<usize> {
    LANGUAGES.iter().position(|known| *known == language.trim())
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("language"))
}

/// The menus exist before the page does, so they start in the last known language.
pub fn restore(app: &AppHandle) {
    let saved = file(app).and_then(|path| fs::read_to_string(path).ok());
    if let Some(index) = saved.as_deref().and_then(position) {
        CURRENT.store(index, Ordering::Relaxed);
    }
}

#[tauri::command]
pub fn set_language(app: AppHandle, language: String) -> Result<(), String> {
    let index = position(&language).ok_or("unknown language")?;
    if CURRENT.swap(index, Ordering::Relaxed) == index {
        return Ok(());
    }
    if let Some(path) = file(&app) {
        let folder = path.parent().map_or(Ok(()), fs::create_dir_all);
        if let Err(error) = folder.and_then(|()| fs::write(&path, &language)) {
            eprintln!("Saving the language failed: {error}");
        }
    }
    #[cfg(desktop)]
    menu::build(&app)
        .and_then(|menu| app.set_menu(menu))
        .and_then(|_| tray::refresh(&app))
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_is_translated_with_its_values() {
        for row in TEXTS {
            for text in row {
                assert!(!text.is_empty(), "{}", row[0]);
                for value in ["{0}", "{1}"] {
                    assert_eq!(text.contains(value), row[0].contains(value), "{}", row[0]);
                }
            }
        }
    }

    #[test]
    fn every_text_used_in_the_code_is_in_the_table() {
        let sources = [
            include_str!("files.rs"),
            include_str!("linked.rs"),
            include_str!("links.rs"),
            include_str!("menu.rs"),
            include_str!("print.rs"),
            include_str!("print/linux.rs"),
            include_str!("print/native.rs"),
            include_str!("tray.rs"),
            include_str!("updates.rs"),
        ];
        let mut used = Vec::new();
        for source in sources {
            for call in ["t(", "fill("] {
                for (start, _) in source.match_indices(call) {
                    let before = source[..start].chars().next_back().unwrap_or(' ');
                    let rest = source[start + call.len()..].trim_start();
                    if before.is_alphanumeric() || "_.!".contains(before) || !rest.starts_with('"') {
                        continue;
                    }
                    used.push(rest[1..].split('"').next().unwrap());
                }
            }
        }
        for text in &used {
            assert!(TEXTS.iter().any(|row| row[0] == *text), "missing: {text}");
        }
        for row in TEXTS {
            assert!(used.contains(&row[0]), "unused: {}", row[0]);
        }
    }

    #[test]
    fn only_known_languages_are_accepted() {
        assert_eq!(position("tr\n"), Some(1));
        assert_eq!(position("ja"), None);
    }
}
