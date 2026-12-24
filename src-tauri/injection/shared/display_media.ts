import { timeout } from './util'

type DisplayAudioConstraints = MediaTrackConstraints & {
  restrictOwnAudio?: ConstrainBoolean
}

type DisplayAudioOptions = Omit<DisplayMediaStreamOptions, 'audio'> & {
  audio?: boolean | DisplayAudioConstraints
  systemAudio?: 'include' | 'exclude'
  windowAudio?: 'window' | 'system' | 'exclude'
}

/** Set Windows display-audio defaults before client mods retain the capture function. */
export function configureDisplayMedia() {
  if (navigator.platform.startsWith('Linux')) return linuxDisplayMedia()
  if (!navigator.platform.startsWith('Win')) return

  const devices = navigator.mediaDevices
  if (!devices?.getDisplayMedia || !devices.getSupportedConstraints) return

  const supported = devices.getSupportedConstraints() as MediaTrackSupportedConstraints & {
    restrictOwnAudio?: boolean
  }
  if (supported.restrictOwnAudio !== true) return

  devices.getDisplayMedia = new Proxy(devices.getDisplayMedia, {
    apply(target, receiver, args: unknown[]) {
      const options = args[0] as DisplayAudioOptions | undefined
      if (!options || typeof options !== 'object') return Reflect.apply(target, receiver, args)

      const audio = options.audio
      if (audio !== true && (typeof audio !== 'object' || audio === null)) {
        return Reflect.apply(target, receiver, args)
      }

      const nextArgs = [...args]
      nextArgs[0] = {
        ...options,
        systemAudio: options.systemAudio === undefined ? 'include' : options.systemAudio,
        // Vencord's mute control excludes system audio without setting audio:false.
        windowAudio: options.windowAudio === undefined
          ? (options.systemAudio === 'exclude' ? 'exclude' : 'window')
          : options.windowAudio,
        audio: {
          ...(typeof audio === 'object' ? audio : {}),
          restrictOwnAudio: true,
        } satisfies DisplayAudioConstraints,
      } satisfies DisplayAudioOptions

      return Reflect.apply(target, receiver, nextArgs)
    }
  })
}

/**
 * Dionysos Glass, Linux : le son du PC vient d'une entrée PipeWire qui mélange toutes les applis sauf
 * Discord (src/share_audio.rs). Celui que Chromium propose contient aussi les voix de l'appel : ceux qui
 * regardent s'entendraient en écho.
 */
function linuxDisplayMedia() {
  const devices = navigator.mediaDevices
  if (!devices?.getDisplayMedia) return

  const original = devices.getDisplayMedia

  // L'entrée et la sortie du mélangeur ne sont pas des appareils à proposer comme micro ou casque.
  // Sur un PC sans micro, le « micro par défaut » serait le son du PC : caché aussi.
  devices.enumerateDevices = async () => {
    const all = await allDevices()
    const others = all.filter((d) => !d.label.includes('Dionysos Glass ('))
    const hasMic = others.some((d) => d.kind === 'audioinput' && d.deviceId !== 'default')
    return hasMic || others.length === all.length ? others : others.filter((d) => d.kind !== 'audioinput')
  }

  devices.getDisplayMedia = async function (options?: DisplayAudioOptions) {
    const wantsAudio = !!options?.audio && options.systemAudio !== 'exclude'
    const stream = await original.call(devices, { ...options, audio: false, systemAudio: 'exclude' } as DisplayMediaStreamOptions)
    if (!wantsAudio) return stream

    // Le partage d'écran reste utilisable si le son n'est pas possible (pas de PipeWire).
    const track = await pcSoundTrack().catch((e) => {
      console.warn('[Dionysos] No PC sound in this stream:', e)
      return null
    })
    if (!track) return stream

    stream.addTrack(track)
    // L'arrêt de l'image arrête aussi le son, que l'arrêt vienne de la page ou du système.
    for (const video of stream.getVideoTracks()) {
      const stop = video.stop.bind(video)
      video.stop = () => {
        stop()
        track.stop()
      }
      video.addEventListener('ended', () => track.stop())
    }
    return stream
  }
}

const allDevices = () => MediaDevices.prototype.enumerateDevices.call(navigator.mediaDevices)

async function pcSoundTrack() {
  const { invoke } = window.__TAURI__.core
  const [id, label] = await invoke('share_audio_start') as [number, string]
  const end = () => invoke('share_audio_stop', { id })
  try {
    const track = await openPcSound(label)
    const stop = track.stop.bind(track)
    track.stop = () => {
      stop()
      end()
    }
    return track
  } catch (e) {
    await end()
    throw e
  }
}

async function openPcSound(label: string) {
  // Chromium cache le nom des appareils tant que la page n'a jamais ouvert de micro.
  if ((await allDevices()).every((d) => !d.label)) {
    const mic = await navigator.mediaDevices.getUserMedia({ audio: true })
    mic.getTracks().forEach((t) => t.stop())
  }

  let device: MediaDeviceInfo | undefined
  for (let i = 0; i < 25 && !device; i++) {
    device = (await allDevices()).find((d) => d.kind === 'audioinput' && d.label.includes(label))
    if (!device) await timeout(150)
  }
  if (!device) throw new Error('virtual input not found')

  // Aucun traitement de voix : il abîme la musique, et le gain automatique change le volume du système.
  const stream = await navigator.mediaDevices.getUserMedia({
    audio: {
      deviceId: { exact: device.deviceId },
      echoCancellation: false,
      noiseSuppression: false,
      autoGainControl: false,
      channelCount: 2,
    },
  })
  return stream.getAudioTracks()[0]
}
