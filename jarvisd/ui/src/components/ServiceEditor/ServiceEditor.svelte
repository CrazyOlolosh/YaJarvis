<script>
  import { act, api } from "#helpers/core.js";
  import { serviceAction } from "#state/connections.js";
  import AccountSettings from "./AccountSettings.svelte";
  import HomeAssistant from "./HomeAssistant.svelte";
  import KeySettings from "./KeySettings.svelte";

  let { service, state: snapshot, refresh } = $props();
  let id = $derived(service.id);
  let multipleKeys = $derived((id === "gemini" && snapshot.gemini_keys?.length > 1) || (id === "elevenlabs" && snapshot.eleven_keys?.length > 1));
  let logout = $derived({ chatgpt: "cg-out", smartlife: "sl-out", xiaomi: "xm-out", youtube: "ya-out" }[id]);
  let body = $state();
  let homeAssistant = $state();
  function action(event) {
    return serviceAction(event.currentTarget, body, refresh);
  }

  function keydown(event) {
    if (event.key !== "Enter") return;
    const target = event.currentTarget;
    if (target.id === "sl-code") body.querySelector("#sl-in")?.click();
    else if (target.id === "ym-token") body.querySelector("#ym-save")?.click();
    else body.querySelector("[data-key]")?.click();
  }
</script>

<p class="cn-about">{service.about}{service.more ? ". " + service.more : ""}</p>
<div class="cn-body" bind:this={body}>
  {#if service.keyField}
    <KeySettings {service} state={snapshot} {action} {keydown} />
  {:else if id === "homeassistant"}
    <HomeAssistant state={snapshot} {refresh} bind:this={homeAssistant} />
  {:else}
    <AccountSettings {id} state={snapshot} {action} {keydown} />
  {/if}
</div>

{#snippet drop(buttonId, label, onclick = action)}
  <div class="row cn-foot">
    <span class="spacer"></span>
    <button type="button" class="btn ghost danger" id={buttonId} {onclick}>{label}</button>
  </div>
{/snippet}

{#if service.keyField && service.on}
  <div class="row cn-foot"><span class="spacer"></span>
    <button type="button" class="btn ghost danger" data-clear={id} onclick={action}>{multipleKeys ? "Убрать все ключи" : "Убрать ключ"}</button>
  </div>
{:else if id === "homeassistant" && service.on}
  {@render drop("ha-disconnect", "Отключить", (event) => homeAssistant.disconnect(event))}
{:else if id !== "chatgpt" && logout && (id === "youtube" ? snapshot.youtube?.account?.signed_in : snapshot[id]?.signed_in)}
  {@render drop(logout, "Выйти")}
{:else if id === "youtube" && snapshot.youtube?.set}
  {@render drop("yt-clear", "Убрать куки")}
{:else if id === "yandex-music" && (snapshot.yandex_music?.configured || snapshot.yandex_music?.accounts?.length > 0)}
  {@render drop("ym-clear", snapshot.yandex_music?.accounts?.length > 1 ? "Выйти из всех" : "Выйти")}
{/if}

<style>
  #wg-file { width: 100%; max-width: 100%; min-width: 0; padding: 10px; height: auto; }
</style>
