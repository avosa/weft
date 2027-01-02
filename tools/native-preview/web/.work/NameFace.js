import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode } from "vue";
const WeftAvatar = { name: "WeftAvatar", render: () => null };
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
export default _defineComponent({
  __name: "NameFace",
  props: {
    url: { type: [String, null], required: false },
    name: { type: String, required: true },
    size: { type: Number, required: false, default: 34 }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return props.url !== undefined ? (_openBlock(), _createBlock(WeftAvatar, {
        key: 0,
        class: "weft-name-face",
        url: props.url,
        name: props.name,
        size: props.size
      }, null, 8, ["url", "name", "size"])) : (_openBlock(), _createBlock(WeftPersonFace, {
        key: 1,
        class: "weft-name-face",
        name: props.name,
        size: props.size
      }, null, 8, ["name", "size"]));
    };
  }
});
