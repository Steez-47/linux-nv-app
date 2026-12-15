import { mount } from 'svelte'
import '@fontsource-variable/inter'
import '@fontsource-variable/jetbrains-mono'
import '../lib/styles/tokens.css'
import '../lib/styles/controls.css'
import './overlay.css'
import Overlay from './Overlay.svelte'

export default mount(Overlay, { target: document.getElementById('overlay')! })
