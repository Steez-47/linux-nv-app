import { mount } from 'svelte'
import '../lib/styles/tokens.css'
import './overlay.css'
import Overlay from './Overlay.svelte'

export default mount(Overlay, { target: document.getElementById('overlay')! })
