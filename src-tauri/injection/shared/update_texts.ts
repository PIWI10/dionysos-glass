// Dionysos Glass : la fenêtre « mise à jour disponible » est celle de Dorion, qui parle de « Dorion » et
// n'a pas de français. Sa page « Themes », qui choisit des fichiers CSS, prend ce nom :
// les thèmes sont chez nous. Ses textes arrivent dans window.__DORION_TRANSLATIONS : on y place les nôtres.
const FR = {
  dorion_updater: {
    update_title: 'Mise à jour de Dionysos Glass',
    update_body: 'Dionysos Glass se met à jour et va se rouvrir tout seul.',
    updates_available: 'Mise à jour disponible',
    updates_available_body: 'Une nouvelle version de Dionysos Glass est disponible. L\'appli va se fermer, se mettre à jour et se rouvrir : termine ton appel d\'abord. Cet avis se coupe dans les réglages de Dorion.',
  },
  common: { yes_please: 'Installer', nope: 'Plus tard', got_it: 'Compris', themes: 'Fichiers CSS' },
}

const EN = {
  dorion_updater: {
    update_title: 'Dionysos Glass update',
    update_body: 'Dionysos Glass is updating and will reopen by itself.',
    updates_available: 'Update available',
    updates_available_body: 'A new version of Dionysos Glass is available. The app will close, update and reopen: finish your call first. This notice can be turned off in Dorion\'s settings.',
  },
  common: { yes_please: 'Install', nope: 'Later', got_it: 'Got it', themes: 'CSS files' },
}

type Texts = Record<string, Record<string, Record<string, string>>>

export function ownUpdateTexts() {
  const french = navigator.language?.startsWith('fr')
  let texts: Texts | undefined

  Object.defineProperty(window, '__DORION_TRANSLATIONS', {
    configurable: true,
    get: () => texts,
    set: (value: Texts) => {
      // Le français n'existe pas chez Dorion : la langue retenue est alors « en ».
      const own = french ? FR : EN
      const en = value?.en
      for (const [section, entries] of Object.entries(own)) {
        if (en?.[section]) Object.assign(en[section], entries)
      }
      texts = value
    },
  })
}
