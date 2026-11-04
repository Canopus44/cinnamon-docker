import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";

const target = document.getElementById("app");

if (!target) {
  throw new Error("Falta el nodo #app en index.html");
}

if (import.meta.env.DEV && location.search.includes("kit")) {
  void import("./dev/KitchenSink.svelte").then(({ default: KitchenSink }) => {
    mount(KitchenSink, { target });
  });
} else {
  mount(App, { target });
}
