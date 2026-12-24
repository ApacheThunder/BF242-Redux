subshader "hind_cockpit_Material0" "StandardMesh/Default"
{
	lighting true;
	materialDiffuse 1 1 1;
	lightingSpecular false;
	texture "texture/Vehicle/Mi24d/Mi24d_cockpit";
}
subshader "hind_cockpit_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.12549 0.12549 0.12549;
	materialSpecularPower 12.5;
	transparent true;
	twosided true;
	depthWrite false;
	texture "texture/Vehicle/cp_glass/cp_glass";
}
