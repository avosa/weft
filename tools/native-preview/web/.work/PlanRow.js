import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)", width: "100%" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 800,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 1 }
};
const _hoisted_6 = ["aria-label"];
const _hoisted_7 = ["aria-label"];
const _hoisted_8 = {
  class: "weft-zstack",
  style: {
    width: "30px",
    height: "30px",
    background: "var(--weft-color-dangerSoft)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "PlanRow",
  props: {
    when: { type: String, required: true },
    note: { type: String, required: true },
    reminded: { type: Boolean, required: false, default: false },
    picked: { type: Boolean, required: false, default: false },
    label: { type: String, required: true },
    remindLabel: { type: String, required: true },
    moveLabel: { type: String, required: true },
    removeLabel: { type: String, required: true }
  },
  emits: ["remind", "move", "remove"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-plan-row weft-hstack",
        style: _normalizeStyle({
          gap: "var(--weft-space-xs)",
          "padding-inline": "var(--weft-space-fine10)",
          height: "58px",
          width: "100%",
          background: "var(--weft-color-surface2)",
          "border-radius": "var(--weft-radius-md)",
          border: `${1.5}px solid ${props.picked ? "var(--weft-color-accent)" : "var(--weft-color-clear)"}`,
          "justify-content": "center"
        })
      }, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("remind")),
          "aria-label": props.remindLabel
        }, [
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: "34px",
              height: "34px",
              background: props.reminded ? "var(--weft-color-accent)" : "var(--weft-color-surface)",
              "border-radius": "var(--weft-radius-pill)"
            })
          }, [
            _createVNode(Icon, {
              name: props.reminded ? "bell" : "bell-off",
              tint: props.reminded ? "var(--weft-color-onAccent)" : "var(--weft-color-fgMuted)",
              size: 13
            }, null, 8, ["name", "tint"])
          ], 4)
        ], 8, _hoisted_1),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[1] || (_cache[1] = ($event) => emit("move")),
          style: { flex: "1 1 0%", "min-width": "0" },
          "aria-label": props.label
        }, [
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.when), 1),
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.note), 1)
          ])
        ], 8, _hoisted_2),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[2] || (_cache[2] = ($event) => emit("move")),
          "aria-label": props.moveLabel
        }, [
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: "30px",
              height: "30px",
              background: props.picked ? "var(--weft-color-accent)" : "var(--weft-color-surface)",
              "border-radius": "var(--weft-radius-pill)"
            })
          }, [
            _createVNode(Icon, {
              name: props.picked ? "check" : "pen",
              tint: props.picked ? "var(--weft-color-onAccent)" : "var(--weft-color-fg)",
              size: 13
            }, null, 8, ["name", "tint"])
          ], 4)
        ], 8, _hoisted_6),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[3] || (_cache[3] = ($event) => emit("remove")),
          "aria-label": props.removeLabel
        }, [
          _createElementVNode("div", _hoisted_8, [
            _createVNode(Icon, {
              name: "x",
              tint: "var(--weft-color-danger)",
              size: 13
            })
          ])
        ], 8, _hoisted_7)
      ], 4);
    };
  }
});
