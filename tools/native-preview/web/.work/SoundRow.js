import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-sm)",
    background: "var(--weft-color-surface2)",
    "border-radius": "var(--weft-radius-xl)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-fgMuted)",
    width: "16px",
    flex: "none",
    "text-align": "center"
  }
};
const _hoisted_4 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)", "--weft-line-limit": 1 }
};
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 1 }
};
const SoundArt = { name: "SoundArt", render: () => null };
export default _defineComponent({
  __name: "SoundRow",
  props: {
    rank: { type: String, required: true },
    artUrl: { type: [String, null], required: false },
    soundId: { type: String, required: true },
    title: { type: String, required: true },
    detail: { type: String, required: true }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-sound-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
        style: { width: "100%" },
        "aria-label": props.title
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.rank), 1),
          _createVNode(SoundArt, {
            url: props.artUrl,
            soundId: props.soundId
          }, null, 8, ["url", "soundId"]),
          _createElementVNode("div", _hoisted_4, [
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.title), 1),
            _createElementVNode("span", _hoisted_6, _toDisplayString(props.detail), 1)
          ]),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
        ])
      ], 8, _hoisted_1);
    };
  }
});
