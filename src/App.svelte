<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";

  let originalText = $state("");
  let generatedReply = $state("");
  let isGenerating = $state(false);
  let selectedPurpose = $state<number>(3);
  let keigoLevel = $state<number>(3);
  let showManualInput = $state(false);
  let manualInput = $state("");
  let errorMessage = $state("");
  let isDarkMode = $state(true);

  let suggestedPurpose = $state<number | null>(null);
  let suggestedLevel = $state<number | null>(null);
  let suggestionReason = $state("");

  const purposes = [
    { id: 1, name: "断る" },
    { id: 2, name: "調整" },
    { id: 3, name: "了承" },
    { id: 4, name: "確認" },
    { id: 5, name: "催促" },
  ];

  const keigoLabels = ["カジュアル", "やや丁寧", "標準", "丁寧", "最敬語"];

  onMount(async () => {
    await listen<string>("clipboard-text", (event) => {
      originalText = event.payload;
      analyzeText();
    });

    await listen<string>("reply-chunk", (event) => {
      generatedReply += event.payload;
    });

    await listen("reply-complete", () => {
      isGenerating = false;
    });

    await listen<{ purpose: number; level: number; reason: string }>(
      "auto-suggestion",
      (event) => {
        suggestedPurpose = event.payload.purpose;
        suggestedLevel = event.payload.level;
        suggestionReason = event.payload.reason;
        selectedPurpose = event.payload.purpose;
        keigoLevel = event.payload.level;
      }
    );

    try {
      const text = await invoke<string>("get_clipboard_text");
      if (text) {
        originalText = text;
        analyzeText();
      }
    } catch (e) {
      console.log("No clipboard text");
    }
  });

  async function analyzeText() {
    if (!originalText.trim()) return;
    try {
      await invoke("analyze_text", { text: originalText });
    } catch (e) {
      console.error("Analysis failed:", e);
    }
  }

  async function generateReply() {
    if (!originalText.trim() && !manualInput.trim()) return;
    isGenerating = true;
    generatedReply = "";
    errorMessage = "";
    try {
      await invoke("generate_reply", {
        originalText: showManualInput ? manualInput : originalText,
        purpose: selectedPurpose,
        keigoLevel: keigoLevel,
      });
    } catch (e: any) {
      console.error("Generation failed:", e);
      errorMessage = e.toString();
      isGenerating = false;
    }
  }

  async function copyToClipboard() {
    if (!generatedReply) return;
    try {
      await invoke("copy_to_clipboard", { text: generatedReply });
      await invoke("hide_window");
    } catch (e) {
      console.error("Copy failed:", e);
    }
  }

  async function closeWindow() {
    await invoke("hide_window");
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      closeWindow();
      return;
    }
    if (e.target instanceof HTMLTextAreaElement) return;
    if (e.key >= "1" && e.key <= "5" && !e.metaKey && !e.ctrlKey) {
      selectedPurpose = parseInt(e.key);
      return;
    }
    if (e.key === "ArrowLeft" || e.key === "[") {
      e.preventDefault();
      keigoLevel = Math.max(1, keigoLevel - 1);
      return;
    }
    if (e.key === "ArrowRight" || e.key === "]") {
      e.preventDefault();
      keigoLevel = Math.min(5, keigoLevel + 1);
      return;
    }
    if ((e.key === " " || e.key === "Enter") && !e.metaKey && !e.shiftKey) {
      if (!isGenerating && !generatedReply) {
        e.preventDefault();
        generateReply();
      }
      return;
    }
    if (e.key === "Enter" && e.metaKey && !e.shiftKey) {
      e.preventDefault();
      copyToClipboard();
      return;
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="container" class:light={!isDarkMode}>
  <div class="window">
    <!-- Header -->
    <div class="header">
      <div class="title">
        <span class="icon">返</span>
        ohenji
      </div>
      <div class="actions">
        <button class="mode-btn" class:active={showManualInput} onclick={() => showManualInput = !showManualInput}>
          {showManualInput ? "手動" : "選択"}
        </button>
        <button class="theme-btn" onclick={() => isDarkMode = !isDarkMode} title={isDarkMode ? "ライトモード" : "ダークモード"}>
          {isDarkMode ? "☀" : "☾"}
        </button>
        <button class="close-btn" onclick={closeWindow}>
          <svg width="10" height="10" viewBox="0 0 10 10">
            <path d="M1 1l8 8M9 1l-8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
        </button>
      </div>
    </div>

    <!-- Content -->
    <div class="content">
      <!-- Input -->
      <div class="input-box">
        {#if showManualInput}
          <textarea
            bind:value={manualInput}
            placeholder="返信内容を入力..."
            class="textarea"
          ></textarea>
        {:else}
          <div class="input-display">
            {#if originalText}
              {originalText.length > 120 ? originalText.slice(0, 120) + "..." : originalText}
            {:else}
              <span class="placeholder">テキストをコピーして ⌘⇧R</span>
            {/if}
          </div>
        {/if}
      </div>

      {#if !generatedReply}
        <!-- Purpose -->
        <div class="section">
          <div class="label">目的 <span class="hint">1-5</span></div>
          <div class="purpose-list">
            {#each purposes as p}
              <button
                class="purpose-item"
                class:selected={selectedPurpose === p.id}
                onclick={() => selectedPurpose = p.id}
              >
                {p.name}
              </button>
            {/each}
          </div>
        </div>

        <!-- Keigo -->
        <div class="section">
          <div class="keigo-header">
            <span class="label">敬語 <span class="hint">←→</span></span>
            <span class="keigo-value">{keigoLabels[keigoLevel - 1]}</span>
          </div>
          <div class="segmented">
            {#each keigoLabels as label, i}
              <button
                class="seg-item"
                class:selected={keigoLevel === i + 1}
                onclick={() => keigoLevel = i + 1}
              >
                {i + 1}
              </button>
            {/each}
          </div>
        </div>

        <!-- Error -->
        {#if errorMessage}
          <div class="error-box">{errorMessage}</div>
        {/if}

        <!-- Generate -->
        <button
          class="primary-btn"
          onclick={generateReply}
          disabled={isGenerating || (!originalText && !manualInput)}
        >
          {isGenerating ? "生成中..." : "返信を生成"}
          {#if !isGenerating}<span class="kbd">Space</span>{/if}
        </button>
      {:else}
        <!-- Result -->
        <div class="result-box">
          {generatedReply}
        </div>
        <div class="result-actions">
          <button class="secondary-btn" onclick={() => { generatedReply = ""; generateReply(); }}>
            再生成
          </button>
          <button class="primary-btn" onclick={copyToClipboard}>
            コピー
            <span class="kbd">⌘↵</span>
          </button>
        </div>
      {/if}
    </div>

    <!-- Footer -->
    <div class="footer">
      <span><span class="kbd">1</span>-<span class="kbd">5</span> 目的</span>
      <span><span class="kbd">←</span><span class="kbd">→</span> 敬語</span>
      <span><span class="kbd">Esc</span> 閉じる</span>
    </div>
  </div>
</div>

<style>
  :global(*) {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
  }

  :global(body) {
    font-family: -apple-system, BlinkMacSystemFont, "Hiragino Sans", sans-serif;
    background: transparent;
    -webkit-font-smoothing: antialiased;
  }

  .container {
    height: 100vh;
    padding: 8px;
    --bg: #1e1e20;
    --bg-secondary: rgba(0, 0, 0, 0.25);
    --border: rgba(255, 255, 255, 0.08);
    --text: rgba(255, 255, 255, 0.9);
    --text-secondary: rgba(255, 255, 255, 0.5);
    --text-tertiary: rgba(255, 255, 255, 0.3);
    --accent: #fff;
    --accent-text: #1e1e20;
    --hover: rgba(255, 255, 255, 0.08);
    --selected-bg: rgba(255, 255, 255, 0.06);
  }

  .container.light {
    --bg: #ffffff;
    --bg-secondary: rgba(0, 0, 0, 0.03);
    --border: rgba(0, 0, 0, 0.08);
    --text: #3d3d3d;
    --text-secondary: #6b6b6b;
    --text-tertiary: #999999;
    --accent: #4a4a4a;
    --accent-text: #fff;
    --hover: rgba(0, 0, 0, 0.05);
    --selected-bg: rgba(0, 0, 0, 0.04);
  }

  .window {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg);
    border-radius: 10px;
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.25);
  }

  .container.light .window {
    box-shadow: 0 8px 32px rgba(0, 0, 0, 0.15);
  }

  .header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 12px 16px;
    border-bottom: 0.5px solid var(--border);
    border-radius: 10px 10px 0 0;
  }

  .title {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    font-weight: 500;
    color: var(--text);
  }

  .icon {
    width: 20px;
    height: 20px;
    background: var(--accent);
    color: var(--accent-text);
    border-radius: 5px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 10px;
    font-weight: 700;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .mode-btn, .theme-btn {
    padding: 4px 10px;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
    background: transparent;
    border: 0.5px solid var(--border);
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .mode-btn:hover, .theme-btn:hover {
    color: var(--text);
    background: var(--hover);
  }

  .mode-btn.active {
    color: var(--text);
    background: var(--hover);
  }

  .close-btn {
    width: 20px;
    height: 20px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: transparent;
    border: none;
    color: var(--text-tertiary);
    border-radius: 5px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .close-btn:hover {
    color: var(--text);
    background: var(--hover);
  }

  .content {
    flex: 1;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    overflow: hidden;
  }

  .input-box {
    background: var(--bg-secondary);
    border-radius: 8px;
    border: 0.5px solid var(--border);
  }

  .textarea {
    width: 100%;
    min-height: 52px;
    max-height: 64px;
    padding: 12px;
    background: transparent;
    border: none;
    color: var(--text);
    font-size: 13px;
    line-height: 1.5;
    resize: none;
  }

  .textarea:focus {
    outline: none;
  }

  .textarea::placeholder {
    color: var(--text-tertiary);
  }

  .input-display {
    padding: 12px;
    min-height: 52px;
    max-height: 64px;
    overflow: hidden;
    color: var(--text);
    font-size: 13px;
    line-height: 1.5;
  }

  .placeholder {
    color: var(--text-tertiary);
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .label {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.3px;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .hint {
    font-size: 10px;
    color: var(--text-tertiary);
    text-transform: none;
    letter-spacing: 0;
  }

  .purpose-list {
    display: flex;
    gap: 6px;
  }

  .purpose-item {
    flex: 1;
    padding: 8px 0;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
    background: var(--selected-bg);
    border: 0.5px solid var(--border);
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.12s;
  }

  .purpose-item:hover {
    color: var(--text);
    background: var(--hover);
  }

  .purpose-item.selected {
    color: var(--accent-text);
    background: var(--accent);
    border-color: transparent;
  }

  .keigo-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .keigo-value {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .segmented {
    display: flex;
    background: var(--selected-bg);
    border-radius: 8px;
    padding: 3px;
  }

  .seg-item {
    flex: 1;
    padding: 6px 0;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
    background: transparent;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.15s;
  }

  .seg-item:hover {
    color: var(--text);
  }

  .seg-item.selected {
    color: var(--accent-text);
    background: var(--accent);
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.15);
  }

  .error-box {
    padding: 10px 12px;
    background: rgba(239, 68, 68, 0.15);
    border: 1px solid rgba(239, 68, 68, 0.3);
    border-radius: 8px;
    color: #f87171;
    font-size: 12px;
    line-height: 1.4;
  }

  .primary-btn {
    padding: 10px 16px;
    font-size: 13px;
    font-weight: 600;
    color: var(--accent-text);
    background: var(--accent);
    border: none;
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.12s;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .primary-btn:hover:not(:disabled) {
    opacity: 0.9;
  }

  .primary-btn:disabled {
    color: var(--text-tertiary);
    background: var(--selected-bg);
    cursor: not-allowed;
  }

  .secondary-btn {
    flex: 1;
    padding: 10px 16px;
    font-size: 13px;
    font-weight: 500;
    color: var(--text-secondary);
    background: var(--selected-bg);
    border: 0.5px solid var(--border);
    border-radius: 8px;
    cursor: pointer;
    transition: all 0.12s;
  }

  .secondary-btn:hover {
    color: var(--text);
    background: var(--hover);
  }

  .kbd {
    padding: 2px 6px;
    font-size: 10px;
    font-weight: 500;
    background: rgba(128, 128, 128, 0.2);
    border-radius: 4px;
  }

  .result-box {
    flex: 1;
    padding: 12px;
    background: var(--bg-secondary);
    border-radius: 8px;
    border: 0.5px solid var(--border);
    color: var(--text);
    font-size: 13px;
    line-height: 1.6;
    white-space: pre-wrap;
    overflow-y: auto;
  }

  .result-actions {
    display: flex;
    gap: 8px;
  }

  .result-actions .primary-btn {
    flex: 2;
  }

  .footer {
    display: flex;
    justify-content: center;
    gap: 20px;
    padding: 10px 16px;
    background: var(--bg-secondary);
    border-top: 0.5px solid var(--border);
    border-radius: 0 0 10px 10px;
    font-size: 10px;
    color: var(--text-tertiary);
  }

  .footer span {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .footer .kbd {
    padding: 1px 4px;
    font-size: 9px;
    background: var(--hover);
    color: var(--text-secondary);
  }
</style>
