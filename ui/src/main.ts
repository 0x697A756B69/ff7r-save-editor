import { mount } from 'svelte';
import '@fontsource-variable/bricolage-grotesque';
import '@fontsource-variable/figtree';
import './app.css';
import App from './App.svelte';

mount(App, { target: document.getElementById('app')! });
