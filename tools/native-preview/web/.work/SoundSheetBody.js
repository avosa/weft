import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock } from "vue";
const _hoisted_1 = {
  class: "weft-sound-sheet-body weft-vstack",
  style: { gap: "var(--weft-space-sm)", width: "100%" }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-title)",
    color: "var(--weft-color-fg)",
    "text-align": "center",
    "--weft-line-limit": 2
  },
  role: "heading",
  "aria-level": "2"
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-fg)" }
};
const _hoisted_5 = {
  key: 1,
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" }
};
import BigAction from "./BigAction.js";
import SheetAction from "./SheetAction.js";
import SongBars from "./SongBars.js";
const WeftSoundCover = { name: "WeftSoundCover", render: () => null };
export default _defineComponent({
  __name: "SoundSheetBody",
  props: {
    artUrl: { type: [String, null], required: false },
    soundId: { type: String, required: true },
    title: { type: String, required: true },
    artist: { type: String, required: false, default: "" },
    artistLeads: { type: Boolean, required: false, default: false },
    playing: { type: Boolean, required: false, default: false },
    canKeep: { type: Boolean, required: false, default: false },
    kept: { type: Boolean, required: false, default: false },
    useLabel: { type: String, required: true },
    keepLabel: { type: String, required: false, default: "" },
    postsLabel: { type: String, required: true }
  },
  emits: ["artist", "use", "keep", "posts"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("artist")),
          style: { "box-shadow": "0 14px 28px var(--weft-color-accentGlow)" },
          "aria-label": props.artist
        }, [
          _createVNode(WeftSoundCover, {
            url: props.artUrl,
            soundId: props.soundId
          }, null, 8, ["url", "soundId"])
        ], 8, _hoisted_2),
        _createElementVNode("span", _hoisted_3, _toDisplayString(props.title), 1),
        props.artistLeads ? (_openBlock(), _createElementBlock("button", {
          key: 0,
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("artist"))
        }, [
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.artist), 1)
        ])) : (_openBlock(), _createElementBlock("span", _hoisted_5, _toDisplayString(props.artist), 1)),
        _createVNode(SongBars, {
          playing: props.playing
        }, null, 8, ["playing"]),
        _createVNode(BigAction, {
          label: props.useLabel,
          mark: "camera",
          onTap: _cache[2] || (_cache[2] = ($event) => emit("use"))
        }, null, 8, ["label"]),
        _createElementVNode("div", _hoisted_6, [
          props.canKeep ? (_openBlock(), _createBlock(SheetAction, {
            key: 0,
            label: props.keepLabel,
            mark: "bookmark",
            tint: props.kept ? "var(--weft-color-accent)" : "var(--weft-color-fg)",
            onTap: _cache[3] || (_cache[3] = ($event) => emit("keep"))
          }, null, 8, ["label", "tint"])) : _createCommentVNode("v-if", true),
          _createVNode(SheetAction, {
            label: props.postsLabel,
            mark: "grid",
            onTap: _cache[4] || (_cache[4] = ($event) => emit("posts"))
          }, null, 8, ["label"])
        ])
      ]);
    };
  }
});
