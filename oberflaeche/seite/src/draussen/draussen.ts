import "@fontsource/barlow/latin-400.css";
import "@fontsource/barlow/latin-500.css";
import "@fontsource/barlow/latin-600.css";
import "@fortawesome/fontawesome-free/css/fontawesome.css";
import "@fortawesome/fontawesome-free/css/solid.css";
import "../../../src/stil.css";
import "./draussen.css";
import { mount } from "svelte";
import { melden } from "../../../src/lib/meldungen.svelte";
import { beginnen, z } from "../../../src/lib/zustand.svelte";
import Meldungen from "../../../src/teile/Meldungen.svelte";
import Unterwegs from "./Unterwegs.svelte";

const target = document.getElementById("app")!;
z.bereich = "draussen";
beginnen()
  .then(() => mount(Unterwegs, { target }))
  .catch((grund: unknown) => {
    mount(Meldungen, { target });
    melden(grund instanceof Error ? grund.message : String(grund));
  });
