import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-onMedia)",
    "--weft-line-limit": 1
  }
};
const _hoisted_3 = ["aria-label"];
const _hoisted_4 = {
  class: "weft-zstack",
  style: {
    width: "32px",
    height: "32px",
    background: "var(--weft-color-ink)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_5 = ["aria-label"];
const _hoisted_6 = {
  class: "weft-zstack",
  style: {
    width: "32px",
    height: "32px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_7 = ["aria-label"];
const _hoisted_8 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-ink)",
    "padding-inline": "var(--weft-space-fine14)",
    height: "32px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
import { ref } from "vue";
const WeftAvatar = { name: "WeftAvatar", render: () => null };
const Icon = { name: "Icon", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "MatchRequestPill",
  props: {
    faceUrl: { type: String, required: false, default: "" },
    who: { type: String, required: true },
    text: { type: String, required: true },
    mode: { type: String, required: false, default: "ask" },
    fanLabel: { type: String, required: false, default: "" },
    declineLabel: { type: String, required: false, default: "" },
    acceptLabel: { type: String, required: false, default: "" },
    acceptIcon: { type: String, required: false, default: "check" }
  },
  emits: ["decline", "accept"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const landed = useWeftLoop("var(--weft-duration-spring)", "once");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-match-request-pill weft-hstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-xs)",
          "padding-inline": "var(--weft-space-xxs)",
          height: "40px",
          background: "var(--weft-color-inkBubble)",
          "border-radius": "var(--weft-radius-pill)",
          border: "1px solid var(--weft-color-onMediaHairline)",
          transform: `translate(${(_unref(landed) - 1) * 30}px, 0px) scale(${0.9 + _unref(landed) * 0.1})`,
          opacity: _unref(landed)
        }),
        "aria-label": props.text,
        role: "group"
      }, [
        _createVNode(WeftAvatar, {
          url: props.faceUrl,
          name: props.who,
          size: 28,
          ringed: false,
          ringTint: "var(--weft-color-clear)"
        }, null, 8, ["url", "name"]),
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.text), 1),
        props.mode === "ask" ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[0] || (_cache[0] = ($event) => emit("decline")),
            "aria-label": props.declineLabel
          }, [
            _createElementVNode("div", _hoisted_4, [
              _createVNode(Icon, {
                name: "x",
                tint: "var(--weft-color-onMedia)",
                size: 14
              })
            ])
          ], 8, _hoisted_3),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("accept")),
            "aria-label": props.acceptLabel
          }, [
            _createElementVNode("div", _hoisted_6, [
              _createVNode(Icon, {
                name: props.acceptIcon,
                tint: "var(--weft-color-ink)",
                size: 14
              }, null, 8, ["name"])
            ])
          ], 8, _hoisted_5)
        ], 64)) : _createCommentVNode("v-if", true),
        props.mode === "fan" ? (_openBlock(), _createElementBlock("button", {
          key: 1,
          class: "weft-button",
          type: "button",
          onClick: _cache[2] || (_cache[2] = ($event) => emit("accept")),
          "aria-label": props.fanLabel
        }, [
          _createElementVNode("span", _hoisted_8, _toDisplayString(props.fanLabel), 1)
        ], 8, _hoisted_7)) : _createCommentVNode("v-if", true)
      ], 12, _hoisted_1);
    };
  }
});
