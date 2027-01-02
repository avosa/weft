import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-fine11)", width: "100%", "justify-content": "center" }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-fine1)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", color: "var(--weft-color-fg)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 400, color: "var(--weft-color-fgMuted)" }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%", "justify-content": "center" }
};
const _hoisted_7 = ["aria-label"];
const _hoisted_8 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    width: "100%",
    height: "44px",
    background: "var(--weft-color-popover)",
    "border-radius": "var(--weft-radius-pill)",
    "text-align": "center",
    "align-content": "center"
  }
};
const _hoisted_9 = ["aria-label"];
const _hoisted_10 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-ink)",
    width: "100%",
    height: "44px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "text-align": "center",
    "align-content": "center"
  }
};
import { ref } from "vue";
const WeftAvatar = { name: "WeftAvatar", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "MatchTeamAsk",
  props: {
    faceUrl: { type: String, required: false, default: "" },
    hostName: { type: String, required: true },
    title: { type: String, required: true },
    line: { type: String, required: true },
    watchLabel: { type: String, required: true },
    playLabel: { type: String, required: true }
  },
  emits: ["watch", "play"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const landed = useWeftLoop("var(--weft-duration-spring)", "once");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-match-team-ask weft-vstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-fine11)",
          padding: "var(--weft-space-sm)",
          width: "100%",
          background: "var(--weft-color-surface2)",
          "border-radius": "var(--weft-radius-xl)",
          transform: `translate(0px, ${(1 - _unref(landed)) * 40}px)`,
          opacity: _unref(landed)
        }),
        "aria-label": props.title,
        role: "group"
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createVNode(WeftAvatar, {
            url: props.faceUrl,
            name: props.hostName,
            size: 38,
            ringed: false,
            ringTint: "var(--weft-color-clear)"
          }, null, 8, ["url", "name"]),
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.title), 1),
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.line), 1)
          ])
        ]),
        _createElementVNode("div", _hoisted_6, [
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[0] || (_cache[0] = ($event) => emit("watch")),
            style: { flex: "1 1 0%", "min-width": "0" },
            "aria-label": props.watchLabel
          }, [
            _createElementVNode("span", _hoisted_8, _toDisplayString(props.watchLabel), 1)
          ], 8, _hoisted_7),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("play")),
            style: { flex: "1 1 0%", "min-width": "0" },
            "aria-label": props.playLabel
          }, [
            _createElementVNode("span", _hoisted_10, _toDisplayString(props.playLabel), 1)
          ], 8, _hoisted_9)
        ])
      ], 12, _hoisted_1);
    };
  }
});
