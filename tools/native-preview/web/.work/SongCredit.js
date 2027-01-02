import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, Fragment as _Fragment, normalizeStyle as _normalizeStyle, withCtx as _withCtx, createBlock as _createBlock } from "vue";
const _hoisted_1 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-snug)" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    "font-weight": 600,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 1
  }
};
const _hoisted_3 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    color: "var(--weft-color-onMediaMuted)",
    "--weft-line-limit": 1
  }
};
const _hoisted_4 = {
  key: 1,
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    color: "var(--weft-color-onMediaMuted)",
    "--weft-line-limit": 1
  }
};
const SongShell = { name: "SongShell", render: () => null };
const WeftSongDisc = { name: "WeftSongDisc", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SongCredit",
  props: {
    artUrl: { type: [String, null], required: false },
    soundId: { type: String, required: true },
    lead: { type: String, required: true },
    trailing: { type: [String, null], required: false },
    named: { type: Boolean, required: false, default: true },
    unnamedLabel: { type: String, required: false, default: "" },
    playing: { type: Boolean, required: false, default: false },
    onGlass: { type: Boolean, required: false, default: true },
    disc: { type: Number, required: false, default: 20 }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createBlock(SongShell, {
        class: "weft-song-credit",
        glass: props.onGlass,
        style: _normalizeStyle({ "box-shadow": `0 1px 3px ${props.onGlass ? "var(--weft-color-clear)" : "var(--weft-color-cast)"}` }),
        "aria-label": props.named ? props.lead : props.unnamedLabel
      }, {
        default: _withCtx(() => [
          _createElementVNode("div", _hoisted_1, [
            _createVNode(WeftSongDisc, {
              url: props.artUrl,
              soundId: props.soundId,
              size: props.disc,
              playing: props.playing
            }, null, 8, ["url", "soundId", "size", "playing"]),
            props.named ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
              _createElementVNode("span", _hoisted_2, _toDisplayString(props.lead), 1),
              props.trailing !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_3, _toDisplayString(props.trailing ?? ""), 1)) : _createCommentVNode("v-if", true),
              _createVNode(Icon, {
                name: "chevron-right",
                tint: "var(--weft-color-onMediaFaint)"
              })
            ], 64)) : (_openBlock(), _createElementBlock("span", _hoisted_4, _toDisplayString(props.unnamedLabel), 1))
          ])
        ]),
        _: 1
      }, 8, ["glass", "style", "aria-label"]);
    };
  }
});
