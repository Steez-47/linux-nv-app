import { mount } from 'svelte'
import './lib/styles/tokens.css'
import './app.css'
import App from './App.svelte'

export default mount(App, { target: document.getElementById('app')! })
