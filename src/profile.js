import profile from '@data/profile.json'

export const link = label => profile.links.find(l => l.label === label).url
export default profile
