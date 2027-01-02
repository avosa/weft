import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = ["aria-label"];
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
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "AskBar",
  props: {
    name: { type: String, required: true },
    label: { type: String, required: true },
    waitingLabel: { type: String, required: true },
    behind: { type: String, required: false, default: "" },
    refuseLabel: { type: String, required: true },
    acceptLabel: { type: String, required: true },
    plain: { type: Boolean, required: false, default: false }
  },
  emits: ["open", "refuse", "accept"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-ask-bar weft-hstack",
        style: { gap: "var(--weft-space-xs)", padding: "var(--weft-space-xxs)" },
        "aria-label": props.label,
        role: "group"
      }, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
          "aria-label": props.waitingLabel
        }, [
          _createElementVNode("div", _hoisted_3, [
            _createVNode(WeftPersonFace, {
              name: props.name,
              size: 26
            }, null, 8, ["name"]),
            _createElementVNode("span", {
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-callout)",
                "font-weight": 700,
                color: props.plain ? "var(--weft-color-fg)" : "var(--weft-color-onMedia)",
                "--weft-line-limit": 1
              })
            }, _toDisplayString(props.name), 5),
            !(props.behind.length === 0) ? (_openBlock(), _createElementBlock("span", {
              key: 0,
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-caption)",
                "font-weight": 800,
                color: props.plain ? "var(--weft-color-fg)" : "var(--weft-color-onMedia)",
                "padding-inline": "var(--weft-space-snug)",
                background: props.plain ? "var(--weft-color-surface)" : "var(--weft-color-onMediaPane)",
                "border-radius": "var(--weft-radius-pill)"
              })
            }, _toDisplayString(props.behind), 5)) : _createCommentVNode("v-if", true)
          ])
        ], 8, _hoisted_2),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("refuse")),
          "aria-label": props.refuseLabel
        }, [
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: "32px",
              height: "32px",
              background: props.plain ? "var(--weft-color-surface)" : "var(--weft-color-onMediaPane)",
              "border-radius": "var(--weft-radius-pill)"
            })
          }, [
            _createVNode(Icon, {
              name: "x",
              tint: props.plain ? "var(--weft-color-fg)" : "var(--weft-color-onMedia)",
              size: 13
            }, null, 8, ["tint"])
          ], 4)
        ], 8, _hoisted_4),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[2] || (_cache[2] = ($event) => emit("accept")),
          "aria-label": props.acceptLabel
        }, [
          _createElementVNode("div", _hoisted_6, [
            _createVNode(Icon, {
              name: "check",
              tint: "var(--weft-color-onAccent)",
              size: 13
            })
          ])
        ], 8, _hoisted_5)
      ], 8, _hoisted_1);
    };
  }
});
