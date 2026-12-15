import { mount } from 'svelte'
import '@fontsource-variable/inter'
import '@fontsource-variable/jetbrains-mono'
import './lib/styles/tokens.css'
import './lib/styles/controls.css'
import './app.css'
import App from './App.svelte'

export default mount(App, { target: document.getElementById('app')! })
