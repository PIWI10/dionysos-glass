// Dionysos Glass : vidéo (caméra, partage d'écran) invisible chez les autres.
//
// Le client web de Discord annonce en dur au serveur vocal les codecs vidéo H264 et VP8, en
// encodage comme en décodage (champ `codecs` des messages JSON de la passerelle vocale), et le
// serveur choisit un codec commun à tous les participants : H264. Le CEF de Linux n'encode ni ne
// décode H264 : l'aperçu local s'affichait, mais rien de lisible ne partait. Quand le moteur n'a pas
// H264, on le retire de la liste annoncée : le serveur prend VP8, que tous les clients Discord lisent.
export function voiceCodecsWithoutH264() {
  const video = RTCRtpSender.getCapabilities?.('video')?.codecs ?? []
  if (video.some(c => c.mimeType === 'video/H264')) return

  const send = WebSocket.prototype.send
  WebSocket.prototype.send = function (data: string | ArrayBufferLike | Blob | ArrayBufferView) {
    if (typeof data === 'string' && data.includes('"codecs"') && data.includes('H264')) {
      try {
        const message = JSON.parse(data)
        const codecs = message?.d?.codecs
        if (Array.isArray(codecs)) {
          const kept = codecs.filter((c: { name?: string }) => c?.name !== 'H264')
          if (kept.length !== codecs.length) {
            message.d.codecs = kept
            data = JSON.stringify(message)
            console.log('[Dionysos] H264 removed from the codecs offered to the voice server (VP8 instead)')
          }
        }
      } catch {
        // pas du JSON : message envoyé tel quel
      }
    }
    return send.call(this, data)
  }
  ;(window as unknown as { __DIONYSOS_VIDEO_CODECS__?: string }).__DIONYSOS_VIDEO_CODECS__ = 'VP8 (no H264 in this engine)'
}
