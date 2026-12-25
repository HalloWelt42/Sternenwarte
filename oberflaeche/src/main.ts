import "@fontsource/barlow/latin-400.css";
import "@fontsource/barlow/latin-500.css";
import "@fontsource/barlow/latin-600.css";
import "@fortawesome/fontawesome-free/css/fontawesome.css";
import "@fortawesome/fontawesome-free/css/solid.css";
import "./stil.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { melden } from "./lib/meldungen.svelte";
import { beginnen } from "./lib/zustand.svelte";

beginnen()
  .then(() => mount(App, { target: document.getElementById("app")! }))
  .catch((grund: unknown) => melden(String(grund)));
