import { waitForDom } from './util'

export async function applyExtraCSS() {
  const { invoke } = window.__TAURI__.core
  const css = await invoke('get_extra_css')
  const style = document.createElement('style')

  style.innerHTML = css
  style.id = 'dorion-extra-css'

  // Append some background-transparenting css if blur_css is true
  if (window.__DORION_CONFIG__.blur !== 'none' && window.__DORION_CONFIG__.blur_css) {
    style.innerHTML += `
      * {
        background: transparent !important;
      }
    `
  }

  document.body.appendChild(style)
}

export async function extraCssChangeWatch() {
  await waitForDom()
  const { event, core } = window.__TAURI__  

  const style = document.createElement('style')
  style.id = 'dorion-os-accent'

  const elm = document.body.appendChild(style)

  // Get the initial color
  const initial = await core.invoke('get_os_accent')
  const setAccentColor = (color: string) => {
    elm.innerText = `html { --os-accent-color: ${color} !important; }`
  }

  setAccentColor(initial)

  event.listen('os_accent_update', (event) => {
    setAccentColor(event.payload as string)
  })
}
