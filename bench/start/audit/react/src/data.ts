export interface Member {
  name: string
  email: string
  role: string
  status: string
}

export const members: Member[] = [
  { name: 'Ada Lovelace', email: 'ada@northwind.example', role: 'Owner', status: 'active' },
  { name: 'Grace Hopper', email: 'grace@northwind.example', role: 'Admin', status: 'active' },
  { name: 'Alan Turing', email: 'alan@northwind.example', role: 'Member', status: 'suspended' },
  { name: 'Katherine Johnson', email: 'katherine@northwind.example', role: 'Member', status: 'active' },
  { name: 'Wilhelmina Featherstone', email: 'wilhelmina.featherstone@partners.example', role: 'Guest', status: 'active' },
  { name: 'Edsger Dijkstra', email: 'edsger@northwind.example', role: 'Member', status: 'invited' },
  { name: 'Barbara Liskov', email: 'barbara@northwind.example', role: 'Member', status: 'active' },
]

export interface Project {
  name: string
  owner: string
  status: 'On track' | 'At risk' | 'Done'
  due: string
}

export const projects: Project[] = [
  { name: 'Annual report', owner: 'Grace Hopper', status: 'On track', due: '4 May 2027' },
  { name: 'Brand refresh', owner: 'Ada Lovelace', status: 'At risk', due: '12 March 2027' },
  { name: 'Customer portal', owner: 'Alan Turing', status: 'On track', due: '30 June 2027' },
  { name: 'Data warehouse', owner: 'Barbara Liskov', status: 'On track', due: '18 August 2027' },
  { name: 'Email templates', owner: 'Ada Lovelace', status: 'Done', due: '2 February 2027' },
  { name: 'Field handbook', owner: 'Edsger Dijkstra', status: 'On track', due: '9 April 2027' },
  { name: 'Hiring plan', owner: 'Grace Hopper', status: 'At risk', due: '21 January 2027' },
  { name: 'Mobile app', owner: 'Alan Turing', status: 'On track', due: '15 October 2027' },
  { name: 'Office move', owner: 'Katherine Johnson', status: 'Done', due: '8 January 2027' },
  { name: 'Partner programme', owner: 'Barbara Liskov', status: 'On track', due: '27 July 2027' },
  { name: 'Quarterly review', owner: 'Ada Lovelace', status: 'On track', due: '1 April 2027' },
  { name: 'Security audit', owner: 'Katherine Johnson', status: 'At risk', due: '16 February 2027' },
  { name: 'Support centre', owner: 'Grace Hopper', status: 'On track', due: '3 September 2027' },
  { name: 'Website launch', owner: 'Edsger Dijkstra', status: 'On track', due: '20 May 2027' },
]
